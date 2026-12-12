//! OAuth 2.0 **PKCE** helpers for Google Drive, Dropbox and OneDrive.
//!
//! The cryptographic and HTTP parts of the flow live here (platform-independent,
//! fully unit-testable offline). The mobile app only has to:
//!
//! 1. call [`begin`] → get `auth_url`, `code_verifier`, `state`;
//! 2. open `auth_url` in a system browser / `ASWebAuthenticationSession`
//!    and capture the `code` from the redirect (verify `state`!);
//! 3. call [`OAuthClient::exchange_code`] with the code + verifier;
//! 4. pass the resulting `access_token` to `WaterMeApp.sync(provider, token)`.
//!
//! No client secret is used (public native client). Tokens are returned to
//! the caller and are **never persisted** by this crate.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use water_me_core::cloud::{HttpMethod, HttpRequest, HttpResponse, HttpTransport, ProviderKind};

#[derive(Debug, thiserror::Error)]
pub enum OAuthError {
    #[error("provider '{0}' does not support OAuth PKCE here")]
    UnsupportedProvider(String),

    #[error("token endpoint returned HTTP {status}: {body}")]
    Http { status: u16, body: String },

    #[error("invalid token response: {0}")]
    InvalidResponse(String),
}

pub type Result<T> = std::result::Result<T, OAuthError>;

// --- Provider configuration -----------------------------------------------

pub struct OAuthProviderConfig {
    pub kind: ProviderKind,
    pub auth_url: &'static str,
    pub token_url: &'static str,
    pub scopes: &'static str,
    /// Extra query parameters needed to obtain a refresh token.
    pub extra_auth_params: &'static [(&'static str, &'static str)],
}

impl OAuthProviderConfig {
    pub fn for_kind(kind: ProviderKind) -> Result<&'static Self> {
        match kind {
            ProviderKind::GoogleDrive => Ok(&GOOGLE),
            ProviderKind::Dropbox => Ok(&DROPBOX),
            ProviderKind::OneDrive => Ok(&ONEDRIVE),
            other => Err(OAuthError::UnsupportedProvider(other.id().to_string())),
        }
    }
}

static GOOGLE: OAuthProviderConfig = OAuthProviderConfig {
    kind: ProviderKind::GoogleDrive,
    auth_url: "https://accounts.google.com/o/oauth2/v2/auth",
    token_url: "https://oauth2.googleapis.com/token",
    scopes:
        "https://www.googleapis.com/auth/drive.appdata https://www.googleapis.com/auth/drive.file",
    extra_auth_params: &[("access_type", "offline"), ("prompt", "consent")],
};

static DROPBOX: OAuthProviderConfig = OAuthProviderConfig {
    kind: ProviderKind::Dropbox,
    auth_url: "https://www.dropbox.com/oauth2/authorize",
    token_url: "https://api.dropboxapi.com/oauth2/token",
    scopes: "files.content.read files.content.write",
    extra_auth_params: &[("token_access_type", "offline")],
};

static ONEDRIVE: OAuthProviderConfig = OAuthProviderConfig {
    kind: ProviderKind::OneDrive,
    auth_url: "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
    token_url: "https://login.microsoftonline.com/common/oauth2/v2.0/token",
    scopes: "Files.ReadWrite.AppFolder offline_access",
    extra_auth_params: &[],
};

// --- PKCE ------------------------------------------------------------------

/// 32 random bytes → base64url → 43-character verifier, plus its S256 challenge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PkcePair {
    pub code_verifier: String,
    pub code_challenge: String,
}

pub fn generate_pkce() -> PkcePair {
    let a = uuid::Uuid::new_v4();
    let b = uuid::Uuid::new_v4();
    let mut bytes = [0u8; 32];
    bytes[..16].copy_from_slice(a.as_bytes());
    bytes[16..].copy_from_slice(b.as_bytes());

    let code_verifier = URL_SAFE_NO_PAD.encode(bytes);
    let mut hasher = Sha256::new();
    hasher.update(code_verifier.as_bytes());
    let code_challenge = URL_SAFE_NO_PAD.encode(hasher.finalize());
    PkcePair {
        code_verifier,
        code_challenge,
    }
}

fn random_state() -> String {
    URL_SAFE_NO_PAD.encode(uuid::Uuid::new_v4().as_bytes())
}

fn form_encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn build_form(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(key, value)| format!("{}={}", form_encode(key), form_encode(value)))
        .collect::<Vec<_>>()
        .join("&")
}

// --- Begin the flow --------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthChallenge {
    /// Provider id to pass back to `WaterMeApp.sync(...)`.
    pub provider: String,
    /// Open this in a system browser / ASWebAuthenticationSession.
    pub auth_url: String,
    /// Keep in memory until the code exchange; never log it.
    pub code_verifier: String,
    /// Compare against the `state` query param on the redirect.
    pub state: String,
    pub redirect_uri: String,
}

pub struct AuthRequest<'a> {
    pub kind: ProviderKind,
    pub client_id: &'a str,
    pub redirect_uri: &'a str,
}

/// Build the authorization URL and the secrets the app must keep until the
/// redirect arrives. Pure function — no network.
pub fn begin(request: &AuthRequest<'_>) -> Result<AuthChallenge> {
    let config = OAuthProviderConfig::for_kind(request.kind)?;
    let pkce = generate_pkce();
    let state = random_state();

    let mut pairs = vec![
        ("response_type", "code"),
        ("client_id", request.client_id),
        ("redirect_uri", request.redirect_uri),
        ("scope", config.scopes),
        ("state", state.as_str()),
        ("code_challenge", pkce.code_challenge.as_str()),
        ("code_challenge_method", "S256"),
    ];
    pairs.extend_from_slice(config.extra_auth_params);

    Ok(AuthChallenge {
        provider: config.kind.id().to_string(),
        auth_url: format!("{}?{}", config.auth_url, build_form(&pairs)),
        code_verifier: pkce.code_verifier,
        state,
        redirect_uri: request.redirect_uri.to_string(),
    })
}

// --- Token endpoint --------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthToken {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_in: Option<u64>,
    pub token_type: String,
    pub obtained_at: DateTime<Utc>,
}

impl OAuthToken {
    /// True when the token is expired (or within 60s of expiry).
    pub fn is_expired(&self, now: DateTime<Utc>) -> bool {
        match self.expires_in {
            Some(seconds) => now >= self.obtained_at + Duration::seconds(seconds as i64 - 60),
            None => false,
        }
    }

    pub fn needs_refresh(&self, now: DateTime<Utc>) -> bool {
        self.refresh_token.is_some() && self.is_expired(now)
    }
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    expires_in: Option<u64>,
    #[serde(default)]
    token_type: Option<String>,
}

pub struct OAuthClient {
    transport: Box<dyn HttpTransport>,
}

impl OAuthClient {
    pub fn new(transport: Box<dyn HttpTransport>) -> Self {
        Self { transport }
    }

    /// Exchange the authorization `code` for tokens (include the verifier
    /// created by [`begin`]).
    pub fn exchange_code(
        &self,
        request: &AuthRequest<'_>,
        code: &str,
        code_verifier: &str,
    ) -> Result<OAuthToken> {
        let config = OAuthProviderConfig::for_kind(request.kind)?;
        let form = build_form(&[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", request.redirect_uri),
            ("client_id", request.client_id),
            ("code_verifier", code_verifier),
        ]);
        self.request_token(config, &form)
    }

    /// Refresh an expired token. Some providers rotate `refresh_token`;
    /// always persist the newest value returned.
    pub fn refresh(
        &self,
        kind: ProviderKind,
        client_id: &str,
        refresh_token: &str,
    ) -> Result<OAuthToken> {
        let config = OAuthProviderConfig::for_kind(kind)?;
        let form = build_form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
            ("client_id", client_id),
        ]);
        self.request_token(config, &form)
    }

    fn request_token(&self, config: &OAuthProviderConfig, form: &str) -> Result<OAuthToken> {
        let request = HttpRequest::new(HttpMethod::Post, config.token_url)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .header("Accept", "application/json")
            .body(form.as_bytes().to_vec());
        let response: HttpResponse =
            self.transport
                .send(&request)
                .map_err(|error| OAuthError::Http {
                    status: 0,
                    body: error.to_string(),
                })?;
        if !response.is_success() {
            return Err(OAuthError::Http {
                status: response.status,
                body: String::from_utf8_lossy(&response.body)
                    .chars()
                    .take(300)
                    .collect(),
            });
        }
        let raw: TokenResponse = serde_json::from_slice(&response.body)
            .map_err(|error| OAuthError::InvalidResponse(error.to_string()))?;
        Ok(OAuthToken {
            access_token: raw.access_token,
            refresh_token: raw.refresh_token,
            expires_in: raw.expires_in,
            token_type: raw.token_type.unwrap_or_else(|| "Bearer".to_string()),
            obtained_at: Utc::now(),
        })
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
        fn send(&self, request: &HttpRequest) -> water_me_core::Result<HttpResponse> {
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

    const TOKEN_JSON: &str = r#"{"access_token":"at-123","refresh_token":"rt-456","expires_in":3600,"token_type":"Bearer"}"#;

    #[test]
    fn pkce_challenge_is_s256_of_verifier() {
        let pair = generate_pkce();
        assert_eq!(pair.code_verifier.len(), 43);
        assert_ne!(pair.code_verifier, pair.code_challenge);

        let mut hasher = Sha256::new();
        hasher.update(pair.code_verifier.as_bytes());
        assert_eq!(
            pair.code_challenge,
            URL_SAFE_NO_PAD.encode(hasher.finalize())
        );
    }

    #[test]
    fn authorization_url_contains_pkce_params() {
        let challenge = begin(&AuthRequest {
            kind: ProviderKind::GoogleDrive,
            client_id: "client.apps.googleusercontent.com",
            redirect_uri: "de.waterme:/oauth2redirect",
        })
        .unwrap();

        assert_eq!(challenge.provider, "google-drive");
        assert!(challenge
            .auth_url
            .starts_with("https://accounts.google.com/"));
        assert!(challenge.auth_url.contains("code_challenge_method=S256"));
        assert!(challenge.auth_url.contains("code_challenge="));
        assert!(challenge.auth_url.contains("state="));
        assert!(challenge
            .auth_url
            .contains("client_id=client.apps.googleusercontent.com"));
        assert!(challenge.auth_url.contains("access_type=offline"));
        assert!(challenge
            .auth_url
            .contains("redirect_uri=de.waterme%3A%2Foauth2redirect"));
        assert_ne!(challenge.state.len(), 0);
    }

    #[test]
    fn exchange_code_posts_form_and_parses_token() {
        let transport = FakeTransport::with(vec![ok(TOKEN_JSON)]);
        let client = OAuthClient::new(Box::new(transport.clone()));
        let token = client
            .exchange_code(
                &AuthRequest {
                    kind: ProviderKind::Dropbox,
                    client_id: "dbx-client",
                    redirect_uri: "https://example.invalid/cb",
                },
                "auth-code",
                "the-verifier",
            )
            .unwrap();

        assert_eq!(token.access_token, "at-123");
        assert_eq!(token.refresh_token.as_deref(), Some("rt-456"));
        assert!(!token.is_expired(Utc::now()));

        let requests = transport.requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].method, HttpMethod::Post);
        assert_eq!(
            requests[0].header_value("Content-Type"),
            Some("application/x-www-form-urlencoded")
        );
        let body = String::from_utf8_lossy(&requests[0].body);
        assert!(body.contains("grant_type=authorization_code"));
        assert!(body.contains("code_verifier=the-verifier"));
        assert!(body.contains("code=auth-code"));
    }

    #[test]
    fn refresh_uses_refresh_grant() {
        let transport = FakeTransport::with(vec![ok(TOKEN_JSON)]);
        let client = OAuthClient::new(Box::new(transport.clone()));
        let token = client
            .refresh(ProviderKind::OneDrive, "ms-client", "rt-456")
            .unwrap();
        assert_eq!(token.access_token, "at-123");

        let requests = transport.requests();
        let body = String::from_utf8_lossy(&requests[0].body);
        assert!(body.contains("grant_type=refresh_token"));
        assert!(body.contains("refresh_token=rt-456"));
    }

    #[test]
    fn non_success_is_reported_with_status() {
        let transport = FakeTransport::with(vec![HttpResponse {
            status: 400,
            body: b"{\"error\":\"invalid_grant\"}".to_vec(),
        }]);
        let client = OAuthClient::new(Box::new(transport));
        let error = client
            .exchange_code(
                &AuthRequest {
                    kind: ProviderKind::GoogleDrive,
                    client_id: "c",
                    redirect_uri: "r",
                },
                "bad",
                "v",
            )
            .unwrap_err();
        assert!(matches!(error, OAuthError::Http { status: 400, .. }));
    }

    #[test]
    fn unsupported_provider_is_rejected() {
        assert!(matches!(
            begin(&AuthRequest {
                kind: ProviderKind::Local,
                client_id: "c",
                redirect_uri: "r",
            }),
            Err(OAuthError::UnsupportedProvider(_))
        ));
    }
}
