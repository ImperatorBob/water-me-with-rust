//! Real REST implementations of [`CloudProvider`] for Google Drive, Dropbox,
//! OneDrive (Microsoft Graph), WebDAV and S3-compatible object storage.
//!
//! All HTTP I/O goes through the injected [`HttpTransport`], so these
//! providers are fully testable without network access and the core crate
//! stays free of HTTP/TLS dependencies.

use crate::cloud::{
    google_drive, CloudProvider, HttpMethod, HttpRequest, HttpResponse, HttpTransport, RemoteBackup,
};
use crate::error::{Error, Result};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine as _;
use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use quick_xml::events::Event;
use quick_xml::Reader;
use serde::Deserialize;
use sha2::{Digest, Sha256};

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

// --- WebDAV ---------------------------------------------------------------

const PROPFIND_BODY: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<D:propfind xmlns:D="DAV:"><D:prop><D:displayname/><D:getcontentlength/><D:getlastmodified/></D:prop></D:propfind>"#;

#[derive(Debug, Clone)]
pub struct WebDavConfig {
    /// Collection URL, e.g. `https://cloud.example.com/remote.php/dav/files/me/water-me/`.
    pub url: String,
    pub username: Option<String>,
    pub password: Option<String>,
}

pub struct WebDavProvider {
    base: String,
    authorization: Option<String>,
    transport: Box<dyn HttpTransport>,
}

impl WebDavProvider {
    pub fn new(config: WebDavConfig, transport: Box<dyn HttpTransport>) -> Result<Self> {
        let mut base = config.url;
        if !base.ends_with('/') {
            base.push('/');
        }
        let authorization = match (config.username, config.password) {
            (Some(user), Some(password)) => Some(format!(
                "Basic {}",
                BASE64.encode(format!("{user}:{password}"))
            )),
            _ => None,
        };
        Ok(Self {
            base,
            authorization,
            transport,
        })
    }

    fn request(&self, method: HttpMethod, url: String) -> HttpRequest {
        let request = HttpRequest::new(method, url);
        match &self.authorization {
            Some(value) => request.header("Authorization", value.clone()),
            None => request,
        }
    }

    fn item_url(&self, name: &str) -> String {
        format!("{}{}", self.base, percent_encode(name))
    }
}

impl CloudProvider for WebDavProvider {
    fn id(&self) -> &str {
        "webdav"
    }

    fn display_name(&self) -> &str {
        "WebDAV"
    }

    fn is_ready(&self) -> bool {
        true
    }

    fn list_backups(&self) -> Result<Vec<RemoteBackup>> {
        let request = self
            .request(HttpMethod::Propfind, self.base.clone())
            .header("Depth", "1")
            .header("Content-Type", "application/xml")
            .body(PROPFIND_BODY.as_bytes().to_vec());
        let response = self.transport.send(&request)?;
        require_success(&response, "WebDAV PROPFIND")?;
        parse_propfind(&response.text()?)
    }

    fn upload(&self, name: &str, data: &[u8]) -> Result<RemoteBackup> {
        // Best effort create the collection; 405 means it already exists.
        let _ = self
            .transport
            .send(&self.request(HttpMethod::Mkcol, self.base.clone()));
        let request = self
            .request(HttpMethod::Put, self.item_url(name))
            .header("Content-Type", "application/json")
            .body(data.to_vec());
        let response = self.transport.send(&request)?;
        require_success(&response, "WebDAV upload")?;
        Ok(RemoteBackup {
            id: name.to_string(),
            name: name.to_string(),
            created_at: Some(Utc::now()),
            size_bytes: data.len() as u64,
        })
    }

    fn download(&self, id: &str) -> Result<Vec<u8>> {
        let response = self
            .transport
            .send(&self.request(HttpMethod::Get, self.item_url(id)))?;
        require_success(&response, "WebDAV download")?;
        Ok(response.body)
    }

    fn delete(&self, id: &str) -> Result<()> {
        let response = self
            .transport
            .send(&self.request(HttpMethod::Delete, self.item_url(id)))?;
        require_success(&response, "WebDAV delete")
    }
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(pair) = std::str::from_utf8(&bytes[index + 1..index + 3]) {
                if let Ok(decoded) = u8::from_str_radix(pair, 16) {
                    out.push(decoded);
                    index += 3;
                    continue;
                }
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

/// Minimal DAV multistatus parser (namespace prefixes are ignored via
/// `local_name()`), so it works with `D:`, `d:` and default namespaces.
fn parse_propfind(xml: &str) -> Result<Vec<RemoteBackup>> {
    let mut reader = Reader::from_reader(xml.as_bytes());
    let mut buf = Vec::new();
    let mut out = Vec::new();

    let mut field = String::new();
    let mut in_response = false;
    let mut href = String::new();
    let mut size = 0u64;
    let mut modified: Option<String> = None;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(element)) => {
                field = String::from_utf8_lossy(element.local_name().as_ref()).to_string();
                if field == "response" {
                    in_response = true;
                }
            }
            Ok(Event::Text(text)) if in_response => {
                let value = text.unescape().unwrap_or_default().trim().to_string();
                match field.as_str() {
                    "href" => href = value,
                    "getcontentlength" => size = value.parse().unwrap_or(0),
                    "getlastmodified" => modified = Some(value),
                    _ => {}
                }
            }
            Ok(Event::End(element)) => {
                let local = String::from_utf8_lossy(element.local_name().as_ref()).into_owned();
                if local == "response" {
                    let name = percent_decode(href.rsplit('/').next().unwrap_or_default());
                    if is_backup_name(&name) {
                        out.push(RemoteBackup {
                            id: name.clone(),
                            name,
                            created_at: modified
                                .as_deref()
                                .and_then(|value| DateTime::parse_from_rfc2822(value).ok())
                                .map(|value| value.with_timezone(&Utc)),
                            size_bytes: size,
                        });
                    }
                    in_response = false;
                    href.clear();
                    size = 0;
                    modified = None;
                }
                field.clear();
            }
            Ok(Event::Eof) => break,
            Err(error) => {
                return Err(Error::Cloud(format!("WebDAV XML parse error: {error}")));
            }
            _ => {}
        }
        buf.clear();
    }
    Ok(out)
}

// --- S3 / SigV4 -------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct S3Config {
    /// e.g. `https://s3.eu-central-1.amazonaws.com` or a MinIO endpoint.
    pub endpoint: String,
    pub bucket: String,
    pub region: String,
    pub access_key: String,
    pub secret_key: String,
    /// Object key prefix, e.g. `water-me/`.
    pub prefix: String,
}

pub struct S3Provider {
    config: S3Config,
    host: String,
    transport: Box<dyn HttpTransport>,
}

fn hex_bytes(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex_bytes(hasher.finalize().as_slice())
}

fn aws_encode(value: &str, encode_slash: bool) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        let keep = byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'_' | b'.' | b'~')
            || (byte == b'/' && !encode_slash);
        if keep {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn canonical_query(query: &[(&str, &str)]) -> String {
    let mut pairs: Vec<(String, String)> = query
        .iter()
        .map(|(key, value)| (aws_encode(key, true), aws_encode(value, true)))
        .collect();
    pairs.sort();
    pairs
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("&")
}

fn host_from_url(url: &str) -> String {
    url.trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or_default()
        .to_string()
}

impl S3Provider {
    pub fn new(config: S3Config, transport: Box<dyn HttpTransport>) -> Self {
        let host = host_from_url(&config.endpoint);
        Self {
            config,
            host,
            transport,
        }
    }

    fn object_path(&self, name: &str) -> String {
        let key = format!("{}{}", self.config.prefix, name);
        format!("/{}/{}", self.config.bucket, aws_encode(&key, false))
    }

    /// Build and sign an AWS Signature V4 request.
    fn signed_request(
        &self,
        method: HttpMethod,
        path: &str,
        query: &[(&str, &str)],
        body: &[u8],
        now: DateTime<Utc>,
    ) -> Result<HttpRequest> {
        let payload_hash = sha256_hex(body);
        let amz_date = now.format("%Y%m%dT%H%M%SZ").to_string();
        let date_stamp = now.format("%Y%m%d").to_string();

        let mut headers = [
            ("host".to_string(), self.host.clone()),
            ("x-amz-content-sha256".to_string(), payload_hash.clone()),
            ("x-amz-date".to_string(), amz_date.clone()),
        ];
        headers.sort_by(|a, b| a.0.cmp(&b.0));
        let canonical_headers = headers
            .iter()
            .map(|(key, value)| format!("{}:{}\n", key, value.trim()))
            .collect::<String>();
        let signed_headers = headers
            .iter()
            .map(|(key, _)| key.as_str())
            .collect::<Vec<_>>()
            .join(";");
        let query_string = canonical_query(query);
        let canonical_request = format!(
            "{}\n{}\n{}\n{}\n{}\n{}",
            method.as_str(),
            path,
            query_string,
            canonical_headers,
            signed_headers,
            payload_hash
        );
        let scope = format!("{}/{}/s3/aws4_request", date_stamp, self.config.region);
        let string_to_sign = format!(
            "AWS4-HMAC-SHA256\n{}\n{}\n{}",
            amz_date,
            scope,
            sha256_hex(canonical_request.as_bytes())
        );

        let mut signing_key = hmac_sha256(
            format!("AWS4{}", self.config.secret_key).as_bytes(),
            date_stamp.as_bytes(),
        );
        signing_key = hmac_sha256(&signing_key, self.config.region.as_bytes());
        signing_key = hmac_sha256(&signing_key, b"s3");
        signing_key = hmac_sha256(&signing_key, b"aws4_request");
        let signature = hex_bytes(&hmac_sha256(&signing_key, string_to_sign.as_bytes()));

        let authorization = format!(
            "AWS4-HMAC-SHA256 Credential={}/{}, SignedHeaders={}, Signature={}",
            self.config.access_key, scope, signed_headers, signature
        );
        let base = self.config.endpoint.trim_end_matches('/');
        let url = if query_string.is_empty() {
            format!("{base}{path}")
        } else {
            format!("{base}{path}?{query_string}")
        };
        Ok(HttpRequest::new(method, url)
            .header("Authorization", authorization)
            .header("x-amz-date", amz_date)
            .header("x-amz-content-sha256", payload_hash)
            .body(body.to_vec()))
    }
}

impl CloudProvider for S3Provider {
    fn id(&self) -> &str {
        "s3"
    }

    fn display_name(&self) -> &str {
        "S3 / compatible"
    }

    fn is_ready(&self) -> bool {
        true
    }

    fn list_backups(&self) -> Result<Vec<RemoteBackup>> {
        let prefix = self.config.prefix.clone();
        let query = [("list-type", "2"), ("prefix", prefix.as_str())];
        let path = format!("/{}", self.config.bucket);
        let request = self.signed_request(HttpMethod::Get, &path, &query, b"", Utc::now())?;
        let response = self.transport.send(&request)?;
        require_success(&response, "S3 list")?;
        parse_s3_list(&response.text()?, &prefix)
    }

    fn upload(&self, name: &str, data: &[u8]) -> Result<RemoteBackup> {
        let path = self.object_path(name);
        let request = self.signed_request(HttpMethod::Put, &path, &[], data, Utc::now())?;
        let response = self.transport.send(&request)?;
        require_success(&response, "S3 upload")?;
        Ok(RemoteBackup {
            id: name.to_string(),
            name: name.to_string(),
            created_at: Some(Utc::now()),
            size_bytes: data.len() as u64,
        })
    }

    fn download(&self, id: &str) -> Result<Vec<u8>> {
        let path = self.object_path(id);
        let request = self.signed_request(HttpMethod::Get, &path, &[], b"", Utc::now())?;
        let response = self.transport.send(&request)?;
        require_success(&response, "S3 download")?;
        Ok(response.body)
    }

    fn delete(&self, id: &str) -> Result<()> {
        let path = self.object_path(id);
        let request = self.signed_request(HttpMethod::Delete, &path, &[], b"", Utc::now())?;
        let response = self.transport.send(&request)?;
        require_success(&response, "S3 delete")
    }
}

fn parse_s3_list(xml: &str, prefix: &str) -> Result<Vec<RemoteBackup>> {
    let mut reader = Reader::from_reader(xml.as_bytes());
    let mut buf = Vec::new();
    let mut out = Vec::new();

    let mut field = String::new();
    let mut in_contents = false;
    let mut key = String::new();
    let mut size = 0u64;
    let mut modified: Option<String> = None;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(element)) => {
                field = String::from_utf8_lossy(element.local_name().as_ref()).to_string();
                if field == "Contents" {
                    in_contents = true;
                    key.clear();
                    size = 0;
                    modified = None;
                }
            }
            Ok(Event::Text(text)) if in_contents => {
                let value = text.unescape().unwrap_or_default().trim().to_string();
                match field.as_str() {
                    "Key" => key = value,
                    "Size" => size = value.parse().unwrap_or(0),
                    "LastModified" => modified = Some(value),
                    _ => {}
                }
            }
            Ok(Event::End(element)) => {
                let local = String::from_utf8_lossy(element.local_name().as_ref()).into_owned();
                if local == "Contents" {
                    let name = key.strip_prefix(prefix).unwrap_or(&key).to_string();
                    if is_backup_name(&name) {
                        out.push(RemoteBackup {
                            id: name.clone(),
                            name,
                            created_at: modified
                                .as_deref()
                                .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
                                .map(|value| value.with_timezone(&Utc)),
                            size_bytes: size,
                        });
                    }
                    in_contents = false;
                }
                field.clear();
            }
            Ok(Event::Eof) => break,
            Err(error) => {
                return Err(Error::Cloud(format!("S3 XML parse error: {error}")));
            }
            _ => {}
        }
        buf.clear();
    }
    Ok(out)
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

    const DAV_XML: &str = r#"<?xml version="1.0"?>
<D:multistatus xmlns:D="DAV:">
  <D:response>
    <D:href>/remote.php/dav/files/me/water-me/water-me-1.json</D:href>
    <D:propstat><D:prop>
      <D:getcontentlength>42</D:getcontentlength>
      <D:getlastmodified>Sun, 13 Dec 2026 07:00:00 GMT</D:getlastmodified>
    </D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat>
  </D:response>
  <D:response>
    <D:href>/remote.php/dav/files/me/water-me/notes.txt</D:href>
    <D:propstat><D:prop><D:getcontentlength>1</D:getcontentlength></D:prop></D:propstat>
  </D:response>
</D:multistatus>"#;

    #[test]
    fn webdav_propfind_parses_multistatus() {
        let list = parse_propfind(DAV_XML).unwrap();
        assert_eq!(list.len(), 1, "non-backup files are filtered out");
        assert_eq!(list[0].id, "water-me-1.json");
        assert_eq!(list[0].size_bytes, 42);
        assert!(list[0].created_at.is_some());
    }

    #[test]
    fn webdav_upload_uses_put_with_basic_auth() {
        let transport = FakeTransport::with(vec![ok(""), ok("")]);
        let provider = WebDavProvider::new(
            WebDavConfig {
                url: "https://dav.example.com/water-me/".to_string(),
                username: Some("user".to_string()),
                password: Some("pass".to_string()),
            },
            Box::new(transport.clone()),
        )
        .unwrap();
        let remote = provider.upload("water-me-1.json", b"{}").unwrap();
        assert_eq!(remote.id, "water-me-1.json");

        let requests = transport.requests();
        assert_eq!(requests.len(), 2, "MKCOL + PUT");
        assert_eq!(requests[0].method, HttpMethod::Mkcol);
        assert_eq!(requests[1].method, HttpMethod::Put);
        assert!(requests[1].url.ends_with("/water-me/water-me-1.json"));
        assert_eq!(
            requests[1].header_value("Authorization"),
            Some("Basic dXNlcjpwYXNz")
        );
        assert_eq!(requests[1].body, b"{}");
    }

    const S3_XML: &str = r#"<?xml version="1.0"?>
<ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/">
  <Name>bucket</Name><Prefix>water-me/</Prefix><KeyCount>1</KeyCount>
  <Contents>
    <Key>water-me/water-me-1.json</Key>
    <LastModified>2026-12-13T07:00:00.000Z</LastModified>
    <Size>99</Size>
  </Contents>
  <Contents>
    <Key>water-me/readme.txt</Key><Size>1</Size>
  </Contents>
</ListBucketResult>"#;

    fn s3_config() -> S3Config {
        S3Config {
            endpoint: "https://s3.example.com".to_string(),
            bucket: "bucket".to_string(),
            region: "eu-central-1".to_string(),
            access_key: "AK".to_string(),
            secret_key: "SK".to_string(),
            prefix: "water-me/".to_string(),
        }
    }

    #[test]
    fn s3_list_parses_xml() {
        let list = parse_s3_list(S3_XML, "water-me/").unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "water-me-1.json");
        assert_eq!(list[0].size_bytes, 99);
        assert!(list[0].created_at.is_some());
    }

    #[test]
    fn s3_upload_is_sigv4_signed() {
        let transport = FakeTransport::with(vec![ok("")]);
        let provider = S3Provider::new(s3_config(), Box::new(transport.clone()));
        provider.upload("water-me-1.json", b"{}").unwrap();

        let requests = transport.requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].method, HttpMethod::Put);
        assert!(requests[0].url.contains("/bucket/water-me/water-me-1.json"));
        let auth = requests[0].header_value("Authorization").unwrap();
        assert!(auth.starts_with("AWS4-HMAC-SHA256 Credential=AK/"));
        assert!(auth.contains("/eu-central-1/s3/aws4_request"));
        assert!(auth.contains("SignedHeaders=host;x-amz-content-sha256;x-amz-date"));
        assert!(requests[0].header_value("x-amz-date").is_some());
    }

    #[test]
    fn sigv4_signature_is_stable_for_a_fixed_time() {
        let transport = FakeTransport::with(vec![ok(""), ok("")]);
        let provider = S3Provider::new(s3_config(), Box::new(transport.clone()));
        let fixed = DateTime::parse_from_rfc3339("2026-01-02T03:04:05Z")
            .unwrap()
            .with_timezone(&Utc);
        let a = provider
            .signed_request(HttpMethod::Get, "/bucket/key", &[], b"", fixed)
            .unwrap();
        let b = provider
            .signed_request(HttpMethod::Get, "/bucket/key", &[], b"", fixed)
            .unwrap();
        assert_eq!(
            a.header_value("Authorization"),
            b.header_value("Authorization")
        );
        assert_ne!(
            a.header_value("Authorization"),
            provider
                .signed_request(HttpMethod::Put, "/bucket/key", &[], b"", fixed)
                .unwrap()
                .header_value("Authorization"),
            "method is part of the signature"
        );
    }

    #[test]
    fn aws_encode_and_percent_decode() {
        assert_eq!(aws_encode("a/b c", false), "a/b%20c");
        assert_eq!(aws_encode("a/b c", true), "a%2Fb%20c");
        assert_eq!(percent_decode("water-me%2D1.json"), "water-me-1.json");
    }
}
