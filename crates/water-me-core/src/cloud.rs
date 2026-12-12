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
/// Kept synchronous and free of HTTP/OAuth dependencies on purpose: the
/// platform layer performs OAuth on its own thread and injects tokens, while
/// the core stays a portable, testable library.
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

// --- Minimal, injectable HTTP abstraction ---------------------------------
//
// The core contains the *logic* of the REST providers but no HTTP client.
// `water-me-http` supplies a real `ureq` transport; tests supply a fake one.
// This keeps the core free of network/TLS dependencies and fully offline-testable.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Patch,
}

impl HttpMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
            Self::Patch => "PATCH",
        }
    }
}

#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub method: HttpMethod,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    pub fn new(method: HttpMethod, url: impl Into<String>) -> Self {
        Self {
            method,
            url: url.into(),
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    pub fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((key.into(), value.into()));
        self
    }

    pub fn body(mut self, body: impl Into<Vec<u8>>) -> Self {
        self.body = body.into();
        self
    }

    pub fn header_value(&self, key: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }
}

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

impl HttpResponse {
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    pub fn text(&self) -> Result<String> {
        String::from_utf8(self.body.clone())
            .map_err(|e| Error::Cloud(format!("response is not UTF-8: {e}")))
    }

    pub fn json<T: serde::de::DeserializeOwned>(&self) -> Result<T> {
        serde_json::from_slice(&self.body)
            .map_err(|e| Error::Cloud(format!("invalid JSON response: {e}")))
    }
}

pub trait HttpTransport: Send + Sync {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse>;
}

// --- Provider registry ----------------------------------------------------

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

    /// Fully implemented providers (a token may still be required at runtime).
    pub fn is_available(self) -> bool {
        matches!(
            self,
            Self::Local | Self::GoogleDrive | Self::Dropbox | Self::OneDrive
        )
    }

    pub fn requires_token(self) -> bool {
        matches!(self, Self::GoogleDrive | Self::Dropbox | Self::OneDrive)
    }

    pub fn token_env_var(self) -> Option<&'static str> {
        match self {
            Self::GoogleDrive => Some("WATER_ME_GOOGLE_TOKEN"),
            Self::Dropbox => Some("WATER_ME_DROPBOX_TOKEN"),
            Self::OneDrive => Some("WATER_ME_ONEDRIVE_TOKEN"),
            _ => None,
        }
    }
}

/// Runtime credentials. Tokens are supplied by the platform (OAuth) or by
/// environment variables for the CLI; they are never persisted by the core.
#[derive(Debug, Clone, Default)]
pub struct CloudCredentials {
    pub google_drive_token: Option<String>,
    pub dropbox_token: Option<String>,
    pub onedrive_token: Option<String>,
}

impl CloudCredentials {
    pub fn from_env() -> Self {
        Self {
            google_drive_token: env_token("WATER_ME_GOOGLE_TOKEN"),
            dropbox_token: env_token("WATER_ME_DROPBOX_TOKEN"),
            onedrive_token: env_token("WATER_ME_ONEDRIVE_TOKEN"),
        }
    }

    pub fn has(&self, kind: ProviderKind) -> bool {
        match kind {
            ProviderKind::GoogleDrive => self.google_drive_token.is_some(),
            ProviderKind::Dropbox => self.dropbox_token.is_some(),
            ProviderKind::OneDrive => self.onedrive_token.is_some(),
            _ => true,
        }
    }
}

fn env_token(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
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

/// Google Drive configuration and endpoint documentation.
///
/// The platform performs OAuth 2.0 (PKCE) and injects the bearer token via
/// [`GoogleDriveConfig`]; the core never stores credentials or shows UI.
pub mod google_drive {
    pub const API_BASE: &str = "https://www.googleapis.com/drive/v3";
    pub const UPLOAD_BASE: &str = "https://www.googleapis.com/upload/drive/v3";
    pub const OAUTH_SCOPES: &[&str] = &[
        "https://www.googleapis.com/auth/drive.appdata",
        "https://www.googleapis.com/auth/drive.file",
    ];
    pub const LIST_FILES: &str =
        "GET /files (q: name contains 'water-me-', fields: id,name,createdTime,size)";
    pub const UPLOAD_FILE: &str = "POST /files?uploadType=multipart (metadata + BackupBundle JSON)";
    pub const DOWNLOAD_FILE: &str = "GET /files/{id}?alt=media";
    pub const DELETE_FILE: &str = "DELETE /files/{id}";

    #[derive(Debug, Clone, Default)]
    pub struct GoogleDriveConfig {
        /// Bearer token supplied by the platform OAuth flow. Never persisted here.
        pub access_token: Option<String>,
        /// Use the hidden `appDataFolder` instead of "My Drive".
        pub appdata_folder: bool,
    }
}

/// Placeholder for providers whose transport is not implemented yet.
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

/// Default local backup directory (relative to the process working directory).
pub const DEFAULT_LOCAL_DIR: &str = "./backups";

/// Build a provider. Remote providers need an injected [`HttpTransport`] and
/// credentials; both are supplied by the application layer, never by the core.
pub fn create_provider(
    kind: ProviderKind,
    local_root: Option<&str>,
    credentials: &CloudCredentials,
    transport: Option<Box<dyn HttpTransport>>,
) -> Result<Box<dyn CloudProvider>> {
    match kind {
        ProviderKind::Local => Ok(Box::new(LocalFolderProvider::new(
            local_root.unwrap_or(DEFAULT_LOCAL_DIR),
        )?)),
        ProviderKind::GoogleDrive | ProviderKind::Dropbox | ProviderKind::OneDrive => {
            let transport = transport.ok_or_else(|| {
                Error::ProviderNotConfigured(
                    kind.id().to_string(),
                    "no HTTP transport configured".to_string(),
                )
            })?;
            let token = match kind {
                ProviderKind::GoogleDrive => credentials.google_drive_token.clone(),
                ProviderKind::Dropbox => credentials.dropbox_token.clone(),
                ProviderKind::OneDrive => credentials.onedrive_token.clone(),
                _ => unreachable!(),
            };
            match kind {
                ProviderKind::GoogleDrive => Ok(Box::new(crate::remote::GoogleDriveProvider::new(
                    token, transport,
                ))),
                ProviderKind::Dropbox => Ok(Box::new(crate::remote::DropboxProvider::new(
                    token, transport,
                ))),
                ProviderKind::OneDrive => Ok(Box::new(crate::remote::OneDriveProvider::new(
                    token, transport,
                ))),
                _ => unreachable!(),
            }
        }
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
                    "implemented"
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
        let credentials = CloudCredentials::default();
        for kind in ProviderKind::ALL
            .iter()
            .copied()
            .filter(|k| !k.is_available())
        {
            let provider = create_provider(kind, None, &credentials, None).unwrap();
            assert!(!provider.is_ready());
            assert!(matches!(
                provider.list_backups(),
                Err(Error::ProviderNotConfigured(..))
            ));
        }
    }

    #[test]
    fn credentials_report_missing_tokens() {
        let credentials = CloudCredentials::default();
        assert!(!credentials.has(ProviderKind::GoogleDrive));
        assert!(credentials.has(ProviderKind::Local));
    }
}
