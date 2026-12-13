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
    Head,
    Propfind,
    Mkcol,
}

impl HttpMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
            Self::Patch => "PATCH",
            Self::Head => "HEAD",
            Self::Propfind => "PROPFIND",
            Self::Mkcol => "MKCOL",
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

    /// All six providers are implemented now.
    pub fn is_available(self) -> bool {
        true
    }

    /// OAuth bearer-token providers (PKCE).
    pub fn requires_token(self) -> bool {
        matches!(self, Self::GoogleDrive | Self::Dropbox | Self::OneDrive)
    }

    /// Every provider except the local folder needs an HTTP transport.
    pub fn needs_transport(self) -> bool {
        !matches!(self, Self::Local)
    }

    pub fn token_env_var(self) -> Option<&'static str> {
        match self {
            Self::GoogleDrive => Some("WATER_ME_GOOGLE_TOKEN"),
            Self::Dropbox => Some("WATER_ME_DROPBOX_TOKEN"),
            Self::OneDrive => Some("WATER_ME_ONEDRIVE_TOKEN"),
            Self::WebDav => Some("WATER_ME_WEBDAV_URL"),
            Self::S3 => Some("WATER_ME_S3_BUCKET"),
            Self::Local => None,
        }
    }
}

/// Runtime credentials. Tokens/keys are supplied by the platform (OAuth /
/// Keystore) or by environment variables for the CLI; they are **never**
/// persisted by the core, in the database or in backups.
#[derive(Debug, Clone, Default)]
pub struct CloudCredentials {
    pub google_drive_token: Option<String>,
    pub dropbox_token: Option<String>,
    pub onedrive_token: Option<String>,

    pub webdav_url: Option<String>,
    pub webdav_username: Option<String>,
    pub webdav_password: Option<String>,

    pub s3_endpoint: Option<String>,
    pub s3_bucket: Option<String>,
    pub s3_region: Option<String>,
    pub s3_access_key: Option<String>,
    pub s3_secret_key: Option<String>,

    /// 32-byte hex key for optional end-to-end backup encryption.
    pub backup_key: Option<String>,
}

impl CloudCredentials {
    pub fn from_env() -> Self {
        Self {
            google_drive_token: env_token("WATER_ME_GOOGLE_TOKEN"),
            dropbox_token: env_token("WATER_ME_DROPBOX_TOKEN"),
            onedrive_token: env_token("WATER_ME_ONEDRIVE_TOKEN"),

            webdav_url: env_token("WATER_ME_WEBDAV_URL"),
            webdav_username: env_token("WATER_ME_WEBDAV_USER"),
            webdav_password: env_token("WATER_ME_WEBDAV_PASSWORD"),

            s3_endpoint: env_token("WATER_ME_S3_ENDPOINT"),
            s3_bucket: env_token("WATER_ME_S3_BUCKET"),
            s3_region: env_token("WATER_ME_S3_REGION"),
            s3_access_key: env_token("WATER_ME_S3_ACCESS_KEY"),
            s3_secret_key: env_token("WATER_ME_S3_SECRET_KEY"),

            backup_key: env_token("WATER_ME_BACKUP_KEY"),
        }
    }

    pub fn has(&self, kind: ProviderKind) -> bool {
        match kind {
            ProviderKind::Local => true,
            ProviderKind::GoogleDrive => self.google_drive_token.is_some(),
            ProviderKind::Dropbox => self.dropbox_token.is_some(),
            ProviderKind::OneDrive => self.onedrive_token.is_some(),
            ProviderKind::WebDav => self.webdav_url.is_some(),
            ProviderKind::S3 => {
                self.s3_bucket.is_some()
                    && self.s3_access_key.is_some()
                    && self.s3_secret_key.is_some()
            }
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
    fn need_transport(
        kind: ProviderKind,
        transport: Option<Box<dyn HttpTransport>>,
    ) -> Result<Box<dyn HttpTransport>> {
        transport.ok_or_else(|| {
            Error::ProviderNotConfigured(
                kind.id().to_string(),
                "no HTTP transport configured".to_string(),
            )
        })
    }

    let provider: Box<dyn CloudProvider> = match kind {
        ProviderKind::Local => Box::new(LocalFolderProvider::new(
            local_root.unwrap_or(DEFAULT_LOCAL_DIR),
        )?),
        ProviderKind::GoogleDrive | ProviderKind::Dropbox | ProviderKind::OneDrive => {
            let transport = need_transport(kind, transport)?;
            let token = match kind {
                ProviderKind::GoogleDrive => credentials.google_drive_token.clone(),
                ProviderKind::Dropbox => credentials.dropbox_token.clone(),
                ProviderKind::OneDrive => credentials.onedrive_token.clone(),
                _ => unreachable!(),
            };
            match kind {
                ProviderKind::GoogleDrive => {
                    Box::new(crate::remote::GoogleDriveProvider::new(token, transport))
                }
                ProviderKind::Dropbox => {
                    Box::new(crate::remote::DropboxProvider::new(token, transport))
                }
                ProviderKind::OneDrive => {
                    Box::new(crate::remote::OneDriveProvider::new(token, transport))
                }
                _ => unreachable!(),
            }
        }
        ProviderKind::WebDav => {
            let transport = need_transport(kind, transport)?;
            let url = credentials.webdav_url.clone().ok_or_else(|| {
                Error::ProviderNotConfigured(
                    "webdav".to_string(),
                    "set WATER_ME_WEBDAV_URL (collection URL)".to_string(),
                )
            })?;
            Box::new(crate::remote::WebDavProvider::new(
                crate::remote::WebDavConfig {
                    url,
                    username: credentials.webdav_username.clone(),
                    password: credentials.webdav_password.clone(),
                },
                transport,
            )?)
        }
        ProviderKind::S3 => {
            let transport = need_transport(kind, transport)?;
            let bucket = credentials.s3_bucket.clone().ok_or_else(|| {
                Error::ProviderNotConfigured(
                    "s3".to_string(),
                    "set WATER_ME_S3_BUCKET / _ACCESS_KEY / _SECRET_KEY".to_string(),
                )
            })?;
            let access_key = credentials.s3_access_key.clone().ok_or_else(|| {
                Error::ProviderNotConfigured(
                    "s3".to_string(),
                    "set WATER_ME_S3_ACCESS_KEY".to_string(),
                )
            })?;
            let secret_key = credentials.s3_secret_key.clone().ok_or_else(|| {
                Error::ProviderNotConfigured(
                    "s3".to_string(),
                    "set WATER_ME_S3_SECRET_KEY".to_string(),
                )
            })?;
            Box::new(crate::remote::S3Provider::new(
                crate::remote::S3Config {
                    endpoint: credentials
                        .s3_endpoint
                        .clone()
                        .unwrap_or_else(|| "https://s3.amazonaws.com".to_string()),
                    bucket,
                    region: credentials
                        .s3_region
                        .clone()
                        .unwrap_or_else(|| "us-east-1".to_string()),
                    access_key,
                    secret_key,
                    prefix: "water-me/".to_string(),
                },
                transport,
            ))
        }
    };

    // E2E: encrypt everything that leaves the device when a key is configured.
    // Local-folder backups stay plaintext for easy manual inspection.
    if kind != ProviderKind::Local {
        if let Some(key) = &credentials.backup_key {
            let cipher = crate::crypto::BackupCipher::from_hex(key)?;
            return Ok(Box::new(crate::crypto::EncryptedCloudProvider::new(
                provider, cipher,
            )));
        }
    }
    Ok(provider)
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
    fn all_providers_are_implemented() {
        assert_eq!(ProviderKind::ALL.len(), 6);
        for kind in ProviderKind::ALL.iter().copied() {
            assert!(kind.is_available(), "{} should be implemented", kind.id());
        }
        assert!(!ProviderKind::Local.needs_transport());
        assert!(ProviderKind::WebDav.needs_transport());
        assert!(ProviderKind::S3.needs_transport());
    }

    #[test]
    fn credentials_report_missing_tokens() {
        let empty = CloudCredentials::default();
        assert!(!empty.has(ProviderKind::GoogleDrive));
        assert!(!empty.has(ProviderKind::WebDav));
        assert!(!empty.has(ProviderKind::S3));
        assert!(empty.has(ProviderKind::Local));

        let configured = CloudCredentials {
            webdav_url: Some("https://dav.example.com/".to_string()),
            s3_bucket: Some("bucket".to_string()),
            s3_access_key: Some("ak".to_string()),
            s3_secret_key: Some("sk".to_string()),
            ..Default::default()
        };
        assert!(configured.has(ProviderKind::WebDav));
        assert!(configured.has(ProviderKind::S3));
    }

    #[test]
    fn missing_credentials_fail_loudly() {
        let credentials = CloudCredentials::default();
        for kind in [ProviderKind::WebDav, ProviderKind::S3] {
            let result = create_provider(kind, None, &credentials, None);
            assert!(
                matches!(result, Err(Error::ProviderNotConfigured(..))),
                "{} should report missing credentials",
                kind.id()
            );
        }
    }

    #[derive(Clone, Default)]
    struct CaptureTransport {
        sent: std::sync::Arc<std::sync::Mutex<Vec<Vec<u8>>>>,
    }

    impl HttpTransport for CaptureTransport {
        fn send(&self, request: &HttpRequest) -> Result<HttpResponse> {
            self.sent.lock().unwrap().push(request.body.clone());
            Ok(HttpResponse {
                status: 200,
                body: br#"{"id":"d1","name":"x.json"}"#.to_vec(),
            })
        }
    }

    fn capture() -> Box<dyn HttpTransport> {
        Box::new(CaptureTransport::default())
    }

    #[test]
    fn webdav_and_s3_providers_can_be_built() {
        let credentials = CloudCredentials {
            webdav_url: Some("https://dav.example.com/water-me/".to_string()),
            s3_bucket: Some("bucket".to_string()),
            s3_access_key: Some("ak".to_string()),
            s3_secret_key: Some("sk".to_string()),
            ..Default::default()
        };

        assert_eq!(
            create_provider(ProviderKind::WebDav, None, &credentials, Some(capture()))
                .unwrap()
                .id(),
            "webdav"
        );
        assert_eq!(
            create_provider(ProviderKind::S3, None, &credentials, Some(capture()))
                .unwrap()
                .id(),
            "s3"
        );
    }

    #[test]
    fn backup_key_encrypts_cloud_uploads() {
        let credentials = CloudCredentials {
            google_drive_token: Some("tok".to_string()),
            backup_key: Some("00".repeat(32)),
            ..Default::default()
        };
        let transport = CaptureTransport::default();

        let provider = create_provider(
            ProviderKind::GoogleDrive,
            None,
            &credentials,
            Some(Box::new(transport.clone())),
        )
        .unwrap();
        provider.upload("x.json", b"plaintext-backup").unwrap();
        {
            // The Drive provider wraps the payload in a multipart body, so
            // check that the encrypted envelope is present and the plaintext
            // is not.
            let sent = transport.sent.lock().unwrap();
            let payload = sent.last().unwrap();
            assert!(payload
                .windows(crate::crypto::ENCRYPTED_MAGIC.len())
                .any(|window| window == crate::crypto::ENCRYPTED_MAGIC));
            assert!(!payload
                .windows(b"plaintext".len())
                .any(|window| window == b"plaintext"));
        }

        // Without a key, uploads stay plaintext (backwards compatible).
        let no_key = CloudCredentials {
            google_drive_token: Some("tok".to_string()),
            ..Default::default()
        };
        let plain = create_provider(
            ProviderKind::GoogleDrive,
            None,
            &no_key,
            Some(Box::new(transport.clone())),
        )
        .unwrap();
        plain.upload("y.json", b"plaintext-backup").unwrap();
        let sent = transport.sent.lock().unwrap();
        let payload = sent.last().unwrap();
        assert!(payload
            .windows(b"plaintext-backup".len())
            .any(|window| window == b"plaintext-backup"));
    }
}
