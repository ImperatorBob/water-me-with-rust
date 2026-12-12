use crate::error::{Error, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteBackup {
    /// Provider-specific opaque identifier (filename / Drive file id / ...).
    pub id: String,
    pub name: String,
    pub created_at: Option<DateTime<Utc>>,
    pub size_bytes: u64,
}

/// Everything the sync engine needs from a cloud service.
///
/// Kept synchronous and free of HTTP/OAuth dependencies on purpose: the mobile
/// layer performs OAuth on its own thread and injects tokens, while the core
/// stays a portable, testable library. A future async transport can implement
/// this same trait behind a blocking facade for FFI.
pub trait CloudProvider: Send + Sync {
    fn id(&self) -> &str;
    fn display_name(&self) -> &str;
    fn is_ready(&self) -> bool {
        true
    }
    /// Newest backup first.
    fn list_backups(&self) -> Result<Vec<RemoteBackup>>;
    fn upload(&self, name: &str, data: &[u8]) -> Result<RemoteBackup>;
    fn download(&self, id: &str) -> Result<Vec<u8>>;
    fn delete(&self, id: &str) -> Result<()>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProviderKind {
    Local,
    GoogleDrive,
    Dropbox,
    OneDrive,
    WebDav,
    S3,
}

impl ProviderKind {
    pub const ALL: &'static [Self] = &[
        Self::Local,
        Self::GoogleDrive,
        Self::Dropbox,
        Self::OneDrive,
        Self::WebDav,
        Self::S3,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::GoogleDrive => "google-drive",
            Self::Dropbox => "dropbox",
            Self::OneDrive => "onedrive",
            Self::WebDav => "webdav",
            Self::S3 => "s3",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Local => "Local folder",
            Self::GoogleDrive => "Google Drive",
            Self::Dropbox => "Dropbox",
            Self::OneDrive => "OneDrive",
            Self::WebDav => "WebDAV",
            Self::S3 => "S3 / compatible",
        }
    }

    pub fn parse(value: &str) -> Result<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|kind| kind.id() == value)
            .ok_or_else(|| Error::Invalid(format!("unknown cloud provider '{value}'")))
    }

    pub fn is_available(self) -> bool {
        matches!(self, Self::Local)
    }
}

/// Fully working provider: stores portable `BackupBundle` JSON files in a
/// directory. Also serves as a local backup target and as a test double.
pub struct LocalFolderProvider {
    root: PathBuf,
}

impl LocalFolderProvider {
    pub fn new(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn safe_name(name: &str) -> String {
        name.chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                    c
                } else {
                    '_'
                }
            })
            .collect()
    }

    fn path_for(&self, id: &str) -> PathBuf {
        self.root.join(Self::safe_name(id))
    }
}

impl CloudProvider for LocalFolderProvider {
    fn id(&self) -> &str {
        "local"
    }

    fn display_name(&self) -> &str {
        "Local folder"
    }

    fn list_backups(&self) -> Result<Vec<RemoteBackup>> {
        let mut out = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let meta = entry.metadata()?;
            if !meta.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            out.push(RemoteBackup {
                id: name.clone(),
                name,
                created_at: meta.modified().ok().map(DateTime::<Utc>::from),
                size_bytes: meta.len(),
            });
        }
        // Backup names are timestamp-prefixed, so descending lexicographic
        // order equals newest-first.
        out.sort_by(|a, b| b.name.cmp(&a.name));
        Ok(out)
    }

    fn upload(&self, name: &str, data: &[u8]) -> Result<RemoteBackup> {
        let safe = Self::safe_name(name);
        fs::write(self.root.join(&safe), data)?;
        Ok(RemoteBackup {
            id: safe.clone(),
            name: safe,
            created_at: Some(Utc::now()),
            size_bytes: data.len() as u64,
        })
    }

    fn download(&self, id: &str) -> Result<Vec<u8>> {
        let path = self.path_for(id);
        if !path.exists() {
            return Err(Error::NotFound(format!("backup '{id}'")));
        }
        Ok(fs::read(path)?)
    }

    fn delete(&self, id: &str) -> Result<()> {
        let path = self.path_for(id);
        if !path.exists() {
            return Err(Error::NotFound(format!("backup '{id}'")));
        }
        fs::remove_file(path)?;
        Ok(())
    }
}

/// Google Drive scaffolding.
///
/// The mobile app performs OAuth 2.0 (PKCE) and injects the bearer token via
/// [`GoogleDriveConfig`]; the core never stores credentials or shows UI.
/// Once an HTTP adapter is wired, these are the exact endpoints to call:
pub mod google_drive {
    pub const API_BASE: &str = "https://www.googleapis.com/drive/v3";
    pub const UPLOAD_BASE: &str = "https://www.googleapis.com/upload/drive/v3";
    pub const OAUTH_SCOPES: &[&str] = &[
        "https://www.googleapis.com/auth/drive.appdata",
        "https://www.googleapis.com/auth/drive.file",
    ];
    /// `GET {API_BASE}/files?q=name contains 'water-me-'&spaces=appDataFolder&fields=files(id,name,createdTime,size)`
    pub const LIST_FILES: &str =
        "GET /files (q: name contains 'water-me-', fields: id,name,createdTime,size)";
    /// `POST {UPLOAD_BASE}/files?uploadType=multipart` with file metadata + BackupBundle JSON.
    pub const UPLOAD_FILE: &str = "POST /files?uploadType=multipart (metadata + BackupBundle JSON)";
    /// `GET {API_BASE}/files/{id}?alt=media`
    pub const DOWNLOAD_FILE: &str = "GET /files/{id}?alt=media";
    /// `DELETE {API_BASE}/files/{id}`
    pub const DELETE_FILE: &str = "DELETE /files/{id}";

    #[derive(Debug, Clone, Default)]
    pub struct GoogleDriveConfig {
        /// Bearer token supplied by the platform OAuth flow. Never persisted here.
        pub access_token: Option<String>,
        /// Use the hidden `appDataFolder` instead of "My Drive".
        pub appdata_folder: bool,
    }
}

/// Placeholder for providers whose OAuth/HTTP adapter is not implemented yet.
/// It fails loudly and explainably instead of pretending to sync.
pub struct PlannedProvider {
    pub kind: ProviderKind,
    pub requirement: String,
}

impl PlannedProvider {
    pub fn new(kind: ProviderKind, requirement: impl Into<String>) -> Self {
        Self {
            kind,
            requirement: requirement.into(),
        }
    }

    fn error(&self) -> Error {
        Error::ProviderNotConfigured(self.kind.id().to_string(), self.requirement.clone())
    }
}

impl CloudProvider for PlannedProvider {
    fn id(&self) -> &str {
        self.kind.id()
    }

    fn display_name(&self) -> &str {
        self.kind.display_name()
    }

    fn is_ready(&self) -> bool {
        false
    }

    fn list_backups(&self) -> Result<Vec<RemoteBackup>> {
        Err(self.error())
    }

    fn upload(&self, _name: &str, _data: &[u8]) -> Result<RemoteBackup> {
        Err(self.error())
    }

    fn download(&self, _id: &str) -> Result<Vec<u8>> {
        Err(self.error())
    }

    fn delete(&self, _id: &str) -> Result<()> {
        Err(self.error())
    }
}

/// Google Drive has a dedicated type so the mobile layer can build it with a
/// token later without touching the sync engine.
#[derive(Debug, Clone, Default)]
pub struct GoogleDriveProvider {
    pub config: google_drive::GoogleDriveConfig,
}

impl GoogleDriveProvider {
    fn error(&self) -> Error {
        Error::ProviderNotConfigured(
            "google-drive".to_string(),
            "OAuth/HTTP adapter not wired yet; inject a token via GoogleDriveConfig and implement the cloud::google_drive endpoints".to_string(),
        )
    }
}

impl CloudProvider for GoogleDriveProvider {
    fn id(&self) -> &str {
        "google-drive"
    }

    fn display_name(&self) -> &str {
        "Google Drive"
    }

    fn is_ready(&self) -> bool {
        false
    }

    fn list_backups(&self) -> Result<Vec<RemoteBackup>> {
        Err(self.error())
    }

    fn upload(&self, _name: &str, _data: &[u8]) -> Result<RemoteBackup> {
        Err(self.error())
    }

    fn download(&self, _id: &str) -> Result<Vec<u8>> {
        Err(self.error())
    }

    fn delete(&self, _id: &str) -> Result<()> {
        Err(self.error())
    }
}

/// Default local backup directory (relative to the process working directory).
pub const DEFAULT_LOCAL_DIR: &str = "./backups";

pub fn create_provider(
    kind: ProviderKind,
    local_root: Option<&str>,
) -> Result<Box<dyn CloudProvider>> {
    match kind {
        ProviderKind::Local => Ok(Box::new(LocalFolderProvider::new(
            local_root.unwrap_or(DEFAULT_LOCAL_DIR),
        )?)),
        ProviderKind::GoogleDrive => Ok(Box::new(GoogleDriveProvider::default())),
        other => Ok(Box::new(PlannedProvider::new(
            other,
            "OAuth/HTTP adapter not implemented yet; add an impl CloudProvider",
        ))),
    }
}

pub fn provider_catalog() -> Vec<(ProviderKind, &'static str)> {
    ProviderKind::ALL
        .iter()
        .map(|kind| {
            (
                *kind,
                if kind.is_available() {
                    "ready"
                } else {
                    "planned"
                },
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_provider_round_trip() {
        let dir = std::env::temp_dir().join(format!("water-me-cloud-{}", uuid::Uuid::new_v4()));
        let provider = LocalFolderProvider::new(dir.clone()).unwrap();

        assert!(provider.list_backups().unwrap().is_empty());
        let remote = provider
            .upload("water-me-test.json", b"{\"ok\":true}")
            .unwrap();
        assert_eq!(provider.list_backups().unwrap().len(), 1);
        assert_eq!(provider.download(&remote.id).unwrap(), b"{\"ok\":true}");
        provider.delete(&remote.id).unwrap();
        assert!(provider.list_backups().unwrap().is_empty());

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn planned_providers_fail_loudly() {
        for kind in ProviderKind::ALL
            .iter()
            .copied()
            .filter(|k| !k.is_available())
        {
            let provider = create_provider(kind, None).unwrap();
            assert!(!provider.is_ready());
            assert!(matches!(
                provider.list_backups(),
                Err(Error::ProviderNotConfigured(..))
            ));
        }
    }
}
