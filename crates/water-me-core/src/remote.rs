//! Real REST implementations of [`CloudProvider`] for Google Drive, Dropbox
//! and OneDrive (Microsoft Graph).
//!
//! All HTTP I/O goes through the injected [`HttpTransport`], so these
//! providers are fully testable without network access and the core crate
//! stays free of HTTP/TLS dependencies.

use crate::cloud::{
    google_drive, CloudProvider, HttpMethod, HttpRequest, HttpResponse, HttpTransport, RemoteBackup,
};
use crate::error::{Error, Result};
use chrono::{DateTime, Utc};
use serde::Deserialize;

fn percent_encode(input: &str) -> String {
    let mut out = String::new();
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn require_success(response: &HttpResponse, context: &str) -> Result<()> {
    if response.is_success() {
        return Ok(());
    }
    let detail: String = String::from_utf8_lossy(&response.body)
        .chars()
        .take(300)
        .collect();
    Err(Error::Cloud(format!(
        "{context}: HTTP {} — {detail}",
        response.status
    )))
}

fn parse_timestamp(value: &Option<String>) -> Option<DateTime<Utc>> {
    value
        .as_ref()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&Utc))
}

fn bearer(token: &Option<String>, provider: &str, env_var: &str) -> Result<String> {
    let token = token.as_deref().ok_or_else(|| {
        Error::ProviderNotConfigured(
            provider.to_string(),
            format!("no access token; set {env_var} or inject it from the platform OAuth flow"),
        )
    })?;
    Ok(format!("Bearer {token}"))
}

fn is_backup_name(name: &str) -> bool {
    name.starts_with("water-me-") && name.ends_with(".json")
}

// --- Google Drive ---------------------------------------------------------

#[derive(Debug, Deserialize)]
struct DriveFileList {
    #[serde(default)]
    files: Vec<DriveFile>,
}

#[derive(Debug, Deserialize)]
struct DriveFile {
    id: String,
    name: String,
    #[serde(rename = "createdTime", default)]
    created_time: Option<String>,
    #[serde(default)]
    size: Option<String>,
}

impl DriveFile {
    fn into_remote(self) -> RemoteBackup {
        RemoteBackup {
            id: self.id,
            name: self.name,
            created_at: parse_timestamp(&self.created_time),
            size_bytes: self.size.and_then(|s| s.parse().ok()).unwrap_or(0),
        }
    }
}

pub struct GoogleDriveProvider {
    pub config: google_drive::GoogleDriveConfig,
    transport: Box<dyn HttpTransport>,
}

impl GoogleDriveProvider {
    pub fn new(token: Option<String>, transport: Box<dyn HttpTransport>) -> Self {
        Self {
            config: google_drive::GoogleDriveConfig {
                access_token: token,
                appdata_folder: true,
            },
            transport,
        }
    }

    pub fn with_config(
        config: google_drive::GoogleDriveConfig,
        transport: Box<dyn HttpTransport>,
    ) -> Self {
        Self { config, transport }
    }

    fn authorization(&self) -> Result<String> {
        bearer(
            &self.config.access_token,
            "google-drive",
            "WATER_ME_GOOGLE_TOKEN",
        )
    }

    fn space(&self) -> &'static str {
        if self.config.appdata_folder {
            "appDataFolder"
        } else {
            "drive"
        }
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
        self.config.access_token.is_some()
    }

    fn list_backups(&self) -> Result<Vec<RemoteBackup>> {
        let query = "name contains 'water-me-' and trashed = false";
        let url = format!(
            "{}/files?q={}&spaces={}&fields=files(id,name,createdTime,size)&orderBy=createdTime%20desc&pageSize=100",
            google_drive::API_BASE,
            percent_encode(query),
            self.space()
        );
        let response = self.transport.send(
            &HttpRequest::new(HttpMethod::Get, url).header("Authorization", self.authorization()?),
        )?;
        require_success(&response, "Google Drive list")?;
        let body: DriveFileList = response.json()?;
        Ok(body
            .files
            .into_iter()
            .filter(|f| is_backup_name(&f.name))
            .map(DriveFile::into_remote)
            .collect())
    }

    fn upload(&self, name: &str, data: &[u8]) -> Result<RemoteBackup> {
        let authorization = self.authorization()?;
        let boundary = format!("water-me-{}", uuid::Uuid::new_v4().simple());
        let parents: Vec<&str> = if self.config.appdata_folder {
            vec!["appDataFolder"]
        } else {
            Vec::new()
        };
        let metadata = serde_json::json!({ "name": name, "parents": parents }).to_string();

        let mut body = Vec::new();
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{metadata}\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(
            format!("--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n")
                .as_bytes(),
        );
        body.extend_from_slice(data);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

        let url = format!(
            "{}/files?uploadType=multipart&fields=id,name,createdTime,size",
            google_drive::UPLOAD_BASE
        );
        let request = HttpRequest::new(HttpMethod::Post, url)
            .header("Authorization", authorization)
            .header(
                "Content-Type",
                format!("multipart/related; boundary={boundary}"),
            )
            .body(body);
        let response = self.transport.send(&request)?;
        require_success(&response, "Google Drive upload")?;
        let file: DriveFile = response.json()?;
        Ok(file.into_remote())
    }

    fn download(&self, id: &str) -> Result<Vec<u8>> {
        let url = format!(
            "{}/files/{}?alt=media",
            google_drive::API_BASE,
            percent_encode(id)
        );
        let response = self.transport.send(
            &HttpRequest::new(HttpMethod::Get, url).header("Authorization", self.authorization()?),
        )?;
        require_success(&response, "Google Drive download")?;
        Ok(response.body)
    }

    fn delete(&self, id: &str) -> Result<()> {
        let url = format!("{}/files/{}", google_drive::API_BASE, percent_encode(id));
        let response = self.transport.send(
            &HttpRequest::new(HttpMethod::Delete, url)
                .header("Authorization", self.authorization()?),
        )?;
        require_success(&response, "Google Drive delete")
    }
}

// --- Dropbox --------------------------------------------------------------

const DROPBOX_API: &str = "https://api.dropboxapi.com/2";
const DROPBOX_CONTENT: &str = "https://content.dropboxapi.com/2";

#[derive(Debug, Deserialize)]
struct DropboxList {
    #[serde(default)]
    entries: Vec<DropboxEntry>,
}

#[derive(Debug, Deserialize)]
struct DropboxEntry {
    id: String,
    name: String,
    #[serde(default)]
    size: Option<u64>,
    #[serde(rename = "client_modified", default)]
    client_modified: Option<String>,
}

impl DropboxEntry {
    fn into_remote(self) -> RemoteBackup {
        RemoteBackup {
            id: self.id,
            name: self.name,
            size_bytes: self.size.unwrap_or(0),
            created_at: parse_timestamp(&self.client_modified),
        }
    }
}

pub struct DropboxProvider {
    token: Option<String>,
    transport: Box<dyn HttpTransport>,
}

impl DropboxProvider {
    pub fn new(token: Option<String>, transport: Box<dyn HttpTransport>) -> Self {
        Self { token, transport }
    }

    fn authorization(&self) -> Result<String> {
        bearer(&self.token, "dropbox", "WATER_ME_DROPBOX_TOKEN")
    }
}

impl CloudProvider for DropboxProvider {
    fn id(&self) -> &str {
        "dropbox"
    }

    fn display_name(&self) -> &str {
        "Dropbox"
    }

    fn is_ready(&self) -> bool {
        self.token.is_some()
    }

    fn list_backups(&self) -> Result<Vec<RemoteBackup>> {
        let request =
            HttpRequest::new(HttpMethod::Post, format!("{DROPBOX_API}/files/list_folder"))
                .header("Authorization", self.authorization()?)
                .header("Content-Type", "application/json")
                .body(r#"{"path":"","limit":200}"#);
        let response = self.transport.send(&request)?;
        require_success(&response, "Dropbox list")?;
        let body: DropboxList = response.json()?;
        Ok(body
            .entries
            .into_iter()
            .filter(|e| is_backup_name(&e.name))
            .map(DropboxEntry::into_remote)
            .collect())
    }

    fn upload(&self, name: &str, data: &[u8]) -> Result<RemoteBackup> {
        let arg = serde_json::json!({
            "path": format!("/{name}"),
            "mode": "add",
            "autorename": true,
            "mute": true
        })
        .to_string();
        let request = HttpRequest::new(HttpMethod::Post, format!("{DROPBOX_CONTENT}/files/upload"))
            .header("Authorization", self.authorization()?)
            .header("Dropbox-API-Arg", arg)
            .header("Content-Type", "application/octet-stream")
            .body(data.to_vec());
        let response = self.transport.send(&request)?;
        require_success(&response, "Dropbox upload")?;
        let body: DropboxEntry = response.json()?;
        Ok(body.into_remote())
    }

    fn download(&self, id: &str) -> Result<Vec<u8>> {
        let arg = serde_json::json!({ "path": id }).to_string();
        let request = HttpRequest::new(
            HttpMethod::Post,
            format!("{DROPBOX_CONTENT}/files/download"),
        )
        .header("Authorization", self.authorization()?)
        .header("Dropbox-API-Arg", arg);
        let response = self.transport.send(&request)?;
        require_success(&response, "Dropbox download")?;
        Ok(response.body)
    }

    fn delete(&self, id: &str) -> Result<()> {
        let request = HttpRequest::new(HttpMethod::Post, format!("{DROPBOX_API}/files/delete_v2"))
            .header("Authorization", self.authorization()?)
            .header("Content-Type", "application/json")
            .body(serde_json::json!({ "path": id }).to_string());
        let response = self.transport.send(&request)?;
        require_success(&response, "Dropbox delete")
    }
}

// --- OneDrive (Microsoft Graph) -------------------------------------------

const GRAPH_APPROOT: &str = "https://graph.microsoft.com/v1.0/me/drive/special/approot";

#[derive(Debug, Deserialize)]
struct GraphList {
    #[serde(default)]
    value: Vec<GraphItem>,
}

#[derive(Debug, Deserialize)]
struct GraphItem {
    id: String,
    name: String,
    #[serde(default)]
    size: Option<u64>,
    #[serde(rename = "createdDateTime", default)]
    created_date_time: Option<String>,
}

impl GraphItem {
    fn into_remote(self) -> RemoteBackup {
        RemoteBackup {
            id: self.id,
            name: self.name,
            size_bytes: self.size.unwrap_or(0),
            created_at: parse_timestamp(&self.created_date_time),
        }
    }
}

pub struct OneDriveProvider {
    token: Option<String>,
    transport: Box<dyn HttpTransport>,
}

impl OneDriveProvider {
    pub fn new(token: Option<String>, transport: Box<dyn HttpTransport>) -> Self {
        Self { token, transport }
    }

    fn authorization(&self) -> Result<String> {
        bearer(&self.token, "onedrive", "WATER_ME_ONEDRIVE_TOKEN")
    }
}

impl CloudProvider for OneDriveProvider {
    fn id(&self) -> &str {
        "onedrive"
    }

    fn display_name(&self) -> &str {
        "OneDrive"
    }

    fn is_ready(&self) -> bool {
        self.token.is_some()
    }

    fn list_backups(&self) -> Result<Vec<RemoteBackup>> {
        let request = HttpRequest::new(HttpMethod::Get, format!("{GRAPH_APPROOT}/children"))
            .header("Authorization", self.authorization()?);
        let response = self.transport.send(&request)?;
        require_success(&response, "OneDrive list")?;
        let body: GraphList = response.json()?;
        Ok(body
            .value
            .into_iter()
            .filter(|item| is_backup_name(&item.name))
            .map(GraphItem::into_remote)
            .collect())
    }

    fn upload(&self, name: &str, data: &[u8]) -> Result<RemoteBackup> {
        let url = format!("{GRAPH_APPROOT}:/{}:/content", percent_encode(name));
        let request = HttpRequest::new(HttpMethod::Put, url)
            .header("Authorization", self.authorization()?)
            .header("Content-Type", "application/octet-stream")
            .body(data.to_vec());
        let response = self.transport.send(&request)?;
        require_success(&response, "OneDrive upload")?;
        let item: GraphItem = response.json()?;
        Ok(item.into_remote())
    }

    fn download(&self, id: &str) -> Result<Vec<u8>> {
        let url = format!("{GRAPH_APPROOT}:/{}:/content", percent_encode(id));
        let request =
            HttpRequest::new(HttpMethod::Get, url).header("Authorization", self.authorization()?);
        let response = self.transport.send(&request)?;
        require_success(&response, "OneDrive download")?;
        Ok(response.body)
    }

    fn delete(&self, id: &str) -> Result<()> {
        let url = format!("{GRAPH_APPROOT}:/{}:", percent_encode(id));
        let request = HttpRequest::new(HttpMethod::Delete, url)
            .header("Authorization", self.authorization()?);
        let response = self.transport.send(&request)?;
        require_success(&response, "OneDrive delete")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct FakeState {
        requests: Vec<HttpRequest>,
        responses: VecDeque<HttpResponse>,
    }

    #[derive(Clone, Default)]
    struct FakeTransport {
        state: Arc<Mutex<FakeState>>,
    }

    impl FakeTransport {
        fn with(responses: Vec<HttpResponse>) -> Self {
            Self {
                state: Arc::new(Mutex::new(FakeState {
                    responses: responses.into(),
                    ..Default::default()
                })),
            }
        }

        fn requests(&self) -> Vec<HttpRequest> {
            self.state.lock().unwrap().requests.clone()
        }
    }

    impl HttpTransport for FakeTransport {
        fn send(&self, request: &HttpRequest) -> Result<HttpResponse> {
            let mut state = self.state.lock().unwrap();
            state.requests.push(request.clone());
            Ok(state.responses.pop_front().unwrap_or(HttpResponse {
                status: 200,
                body: b"{}".to_vec(),
            }))
        }
    }

    fn ok(body: &str) -> HttpResponse {
        HttpResponse {
            status: 200,
            body: body.as_bytes().to_vec(),
        }
    }

    #[test]
    fn drive_upload_builds_multipart_request() {
        let transport = FakeTransport::with(vec![ok(
            r#"{"id":"d1","name":"water-me-x.json","createdTime":"2026-01-02T03:04:05Z","size":"12"}"#,
        )]);
        let provider =
            GoogleDriveProvider::new(Some("tok".to_string()), Box::new(transport.clone()));
        let remote = provider
            .upload("water-me-x.json", b"{\"plants\":[]}")
            .unwrap();

        assert_eq!(remote.id, "d1");
        assert_eq!(remote.size_bytes, 12);
        let requests = transport.requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].method, HttpMethod::Post);
        assert!(requests[0].url.contains("uploadType=multipart"));
        assert_eq!(
            requests[0].header_value("Authorization"),
            Some("Bearer tok")
        );
        let body = String::from_utf8_lossy(&requests[0].body);
        assert!(body.contains("\"name\":\"water-me-x.json\""));
        assert!(body.contains("--water-me-"));
        assert!(body.contains("{\"plants\":[]}"));
    }

    #[test]
    fn drive_list_parses_file_metadata() {
        let transport = FakeTransport::with(vec![ok(
            r#"{"files":[{"id":"d1","name":"water-me-1.json","createdTime":"2026-01-02T03:04:05Z","size":"42"},{"id":"x","name":"other.txt","size":"1"}]}"#,
        )]);
        let provider =
            GoogleDriveProvider::new(Some("tok".to_string()), Box::new(transport.clone()));
        let list = provider.list_backups().unwrap();

        assert_eq!(list.len(), 1, "non-backup files are filtered out");
        assert_eq!(list[0].size_bytes, 42);
        assert!(list[0].created_at.is_some());
        assert!(transport.requests()[0].url.contains("spaces=appDataFolder"));
    }

    #[test]
    fn dropbox_upload_uses_api_arg_header() {
        let transport = FakeTransport::with(vec![ok(
            r#"{"id":"id:abc","name":"water-me-x.json","size":7,"client_modified":"2026-01-02T03:04:05Z"}"#,
        )]);
        let provider = DropboxProvider::new(Some("tok".to_string()), Box::new(transport.clone()));
        let remote = provider.upload("water-me-x.json", b"1234567").unwrap();

        assert_eq!(remote.id, "id:abc");
        let requests = transport.requests();
        assert!(requests[0]
            .url
            .contains("content.dropboxapi.com/2/files/upload"));
        assert!(requests[0]
            .header_value("Dropbox-API-Arg")
            .unwrap()
            .contains("/water-me-x.json"));
    }

    #[test]
    fn onedrive_list_and_download() {
        let transport = FakeTransport::with(vec![
            ok(
                r#"{"value":[{"id":"g1","name":"water-me-1.json","size":9,"createdDateTime":"2026-01-02T03:04:05Z"}]}"#,
            ),
            HttpResponse {
                status: 200,
                body: b"backup-bytes".to_vec(),
            },
        ]);
        let provider = OneDriveProvider::new(Some("tok".to_string()), Box::new(transport.clone()));
        let list = provider.list_backups().unwrap();
        assert_eq!(list.len(), 1);
        let bytes = provider.download("water-me-1.json").unwrap();
        assert_eq!(bytes, b"backup-bytes");
        assert_eq!(transport.requests()[1].method, HttpMethod::Get);
    }

    #[test]
    fn missing_token_fails_cleanly() {
        let transport = FakeTransport::default();
        let provider = GoogleDriveProvider::new(None, Box::new(transport));
        assert!(!provider.is_ready());
        assert!(matches!(
            provider.list_backups(),
            Err(Error::ProviderNotConfigured(..))
        ));
    }
}
