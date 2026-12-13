//! UniFFI facade for the Water Me core.
//!
//! The Android app talks to Rust through a deliberately small surface:
//! every method returns a **JSON string** and takes only primitives
//! (`String`, `bool`, `u32`, `Option<…>`). That avoids UniFFI type-mapping
//! issues for `chrono`/`uuid`/enum types and lets Kotlin deserialize
//! with its own JSON tooling.
//!
//! All blocking work (SQLite, HTTP sync) happens in this layer; call it from a
//! background thread / coroutine on Android.

uniffi::setup_scaffolding!();

use std::sync::{Arc, Mutex, MutexGuard};
use water_me_core::backup::{self, BackupBundle};
use water_me_core::cloud::{self, CloudCredentials, CloudProvider, HttpTransport, ProviderKind};
use water_me_core::model::{LightLevel, Plant, SpeciesProfile, WateringEvent, WateringSchedule};
use water_me_core::store::Store;
use water_me_core::sync::SyncEngine;
use water_me_http::UreqTransport;

/// Errors crossing the FFI boundary. All Rust errors are flattened into a
/// human-readable message so foreign code has one stable error type.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum WaterMeError {
    #[error("{detail}")]
    Generic { detail: String },
}

type FfiResult<T> = Result<T, WaterMeError>;

fn err<E: std::fmt::Display>(error: E) -> WaterMeError {
    WaterMeError::Generic {
        detail: error.to_string(),
    }
}

fn to_json<T: serde::Serialize>(value: &T) -> FfiResult<String> {
    serde_json::to_string(value).map_err(err)
}

/// The single object exposed to Kotlin. Thread-safe (all calls are
/// serialized through a mutex), so it can be shared from any thread.
#[derive(uniffi::Object)]
pub struct WaterMeApp {
    store: Mutex<Store>,
}

// Private helpers live in a separate impl block: `#[uniffi::export]` would
// otherwise try to expose them to foreign code.
impl WaterMeApp {
    fn lock(&self) -> FfiResult<MutexGuard<'_, Store>> {
        self.store
            .lock()
            .map_err(|e| err(format!("store lock poisoned: {e}")))
    }

    fn one_plant(store: &Store, needle: &str) -> FfiResult<Plant> {
        let matches = store.find_plant(needle).map_err(err)?;
        match matches.len() {
            0 => Err(WaterMeError::Generic {
                detail: format!("keine Pflanze gefunden für '{needle}'"),
            }),
            1 => Ok(matches.into_iter().next().expect("exactly one match")),
            _ => Err(WaterMeError::Generic {
                detail: format!("mehrdeutig: {} Treffer für '{needle}'", matches.len()),
            }),
        }
    }

    /// Tokens are injected by the platform OAuth flow; env vars are only a
    /// fallback for desktop/CLI-style use.
    fn credentials(kind: ProviderKind, token: Option<String>) -> CloudCredentials {
        let mut credentials = CloudCredentials::from_env();
        if let Some(token) = token {
            match kind {
                ProviderKind::GoogleDrive => credentials.google_drive_token = Some(token),
                ProviderKind::Dropbox => credentials.dropbox_token = Some(token),
                ProviderKind::OneDrive => credentials.onedrive_token = Some(token),
                _ => {}
            }
        }
        credentials
    }

    fn provider(
        kind: ProviderKind,
        store: &Store,
        token: Option<String>,
    ) -> FfiResult<Box<dyn CloudProvider>> {
        let settings = store.settings().map_err(err)?;
        let transport: Option<Box<dyn HttpTransport>> = if kind.needs_transport() {
            Some(Box::new(UreqTransport::new()))
        } else {
            None
        };
        cloud::create_provider(
            kind,
            settings.local_backup_dir.as_deref(),
            &Self::credentials(kind, token),
            transport,
        )
        .map_err(err)
    }
}

#[uniffi::export]
impl WaterMeApp {
    /// Open (or create) the SQLite database at `db_path`.
    #[uniffi::constructor]
    pub fn new(db_path: String) -> FfiResult<Arc<Self>> {
        let store = Store::open(&db_path).map_err(err)?;
        Ok(Arc::new(Self {
            store: Mutex::new(store),
        }))
    }

    /// In-memory database — handy for tests and previews.
    #[uniffi::constructor]
    pub fn in_memory() -> FfiResult<Arc<Self>> {
        let store = Store::in_memory().map_err(err)?;
        Ok(Arc::new(Self {
            store: Mutex::new(store),
        }))
    }

    pub fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }

    // --- Plants -----------------------------------------------------------

    pub fn plant_list(&self, include_archived: bool) -> FfiResult<String> {
        let store = self.lock()?;
        to_json(&store.plants(include_archived).map_err(err)?)
    }

    pub fn plant_add(
        &self,
        name: String,
        species: Option<String>,
        room: Option<String>,
        interval_days: Option<u32>,
        amount_ml: Option<u32>,
    ) -> FfiResult<String> {
        let store = self.lock()?;
        let mut plant = Plant::new(&name);
        plant.room = room.unwrap_or_default();
        if let Some(key) = species {
            match store.species_by_key(&key).map_err(err)? {
                Some(profile) => {
                    plant.species_key = Some(profile.key.clone());
                    plant.species_display = profile.display_name.clone();
                    plant.schedule = profile.default_schedule.clone();
                }
                None => plant.species_display = key,
            }
        }
        if let Some(days) = interval_days {
            plant.schedule.interval_days = days;
        }
        if let Some(ml) = amount_ml {
            plant.schedule.amount_ml = ml;
        }
        store.upsert_plant(&plant).map_err(err)?;
        to_json(&plant)
    }

    pub fn plant_show(&self, needle: String) -> FfiResult<String> {
        let store = self.lock()?;
        to_json(&Self::one_plant(&store, &needle)?)
    }

    pub fn plant_archive(&self, needle: String) -> FfiResult<String> {
        let store = self.lock()?;
        let mut plant = Self::one_plant(&store, &needle)?;
        plant.archived = true;
        plant.touch();
        store.upsert_plant(&plant).map_err(err)?;
        to_json(&plant)
    }

    // --- Watering ---------------------------------------------------------

    pub fn water(
        &self,
        needle: String,
        amount_ml: Option<u32>,
        notes: Option<String>,
    ) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = Self::one_plant(&store, &needle)?;
        let mut event = WateringEvent::new(plant.id, amount_ml.unwrap_or(plant.schedule.amount_ml));
        event.notes = notes.unwrap_or_default();
        store.add_event(&event).map_err(err)?;
        to_json(&event)
    }

    pub fn due(&self) -> FfiResult<String> {
        let store = self.lock()?;
        to_json(&store.due(chrono::Utc::now()).map_err(err)?)
    }

    pub fn history(&self, needle: String, limit: u32) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = Self::one_plant(&store, &needle)?;
        to_json(&store.events(Some(plant.id), limit as usize).map_err(err)?)
    }

    // --- Species catalogue ------------------------------------------------

    pub fn species_list(&self) -> FfiResult<String> {
        let store = self.lock()?;
        to_json(&store.species().map_err(err)?)
    }

    pub fn species_add(
        &self,
        key: String,
        name: String,
        interval_days: u32,
        amount_ml: u32,
        notes: Option<String>,
    ) -> FfiResult<String> {
        let profile = SpeciesProfile {
            key,
            display_name: name,
            botanical_name: None,
            water_notes: notes.unwrap_or_default(),
            light: LightLevel::default(),
            default_schedule: WateringSchedule {
                interval_days,
                amount_ml,
                ..WateringSchedule::default()
            },
            builtin: false,
            updated_at: chrono::Utc::now(),
        };
        let store = self.lock()?;
        store.upsert_species(&profile).map_err(err)?;
        to_json(&profile)
    }

    // --- Backup -----------------------------------------------------------

    /// Export the whole state as a portable `BackupBundle` JSON string.
    pub fn backup_export(&self) -> FfiResult<String> {
        let store = self.lock()?;
        backup::export_bundle(&store)
            .map_err(err)?
            .to_json()
            .map_err(err)
    }

    /// Merge a `BackupBundle` JSON string into the local store.
    pub fn backup_import(&self, bundle_json: String) -> FfiResult<String> {
        let bundle = BackupBundle::from_json(&bundle_json).map_err(err)?;
        let store = self.lock()?;
        to_json(&backup::import_bundle(&store, &bundle).map_err(err)?)
    }

    // --- Cloud / Sync ------------------------------------------------------

    pub fn cloud_providers(&self) -> FfiResult<String> {
        let credentials = CloudCredentials::from_env();
        let catalog: Vec<_> = cloud::provider_catalog()
            .into_iter()
            .map(|(kind, status)| {
                serde_json::json!({
                    "id": kind.id(),
                    "display_name": kind.display_name(),
                    "status": status,
                    "requires_token": kind.requires_token(),
                    "needs_transport": kind.needs_transport(),
                    "token_env_var": kind.token_env_var(),
                    "token_present": credentials.has(kind),
                })
            })
            .collect();
        to_json(&catalog)
    }

    pub fn cloud_configure(&self, path: String) -> FfiResult<String> {
        let store = self.lock()?;
        let mut settings = store.settings().map_err(err)?;
        settings.local_backup_dir = Some(path.clone());
        settings.preferred_provider = Some("local".to_string());
        store.set_settings(&settings).map_err(err)?;
        Ok(serde_json::json!({ "local_backup_dir": path }).to_string())
    }

    /// Full two-way sync. `token` is the OAuth access token supplied by the
    /// platform (falls back to environment variables for desktop use).
    pub fn sync(&self, provider: String, token: Option<String>) -> FfiResult<String> {
        let kind = ProviderKind::parse(&provider).map_err(err)?;
        let store = self.lock()?;
        let cloud = Self::provider(kind, &store, token)?;
        to_json(
            &SyncEngine::new(&store, cloud.as_ref())
                .sync()
                .map_err(err)?,
        )
    }

    pub fn cloud_list(&self, provider: String, token: Option<String>) -> FfiResult<String> {
        let kind = ProviderKind::parse(&provider).map_err(err)?;
        let store = self.lock()?;
        let cloud = Self::provider(kind, &store, token)?;
        to_json(&cloud.list_backups().map_err(err)?)
    }

    pub fn cloud_restore(&self, provider: String, token: Option<String>) -> FfiResult<String> {
        let kind = ProviderKind::parse(&provider).map_err(err)?;
        let store = self.lock()?;
        let cloud = Self::provider(kind, &store, token)?;
        to_json(
            &SyncEngine::new(&store, cloud.as_ref())
                .restore_latest()
                .map_err(err)?,
        )
    }

    // --- Misc -------------------------------------------------------------

    pub fn stats(&self) -> FfiResult<String> {
        let store = self.lock()?;
        let settings = store.settings().map_err(err)?;
        to_json(&serde_json::json!({
            "plants": store.plants(false).map_err(err)?.len(),
            "events": store.all_events().map_err(err)?.len(),
            "species": store.species().map_err(err)?.len(),
            "due": store.due(chrono::Utc::now()).map_err(err)?.len(),
            "device_id": settings.device_id,
            "last_sync_at": settings.last_sync_at,
            "schema_version": store.schema_version(),
        }))
    }

    /// Seed a few example plants (idempotent).
    pub fn demo(&self) -> FfiResult<String> {
        let store = self.lock()?;
        let samples = [
            ("Monstera", "monstera", "Wohnzimmer"),
            ("Bogenhanf", "sansevieria", "Schlafzimmer"),
            ("Gummibaum", "ficus", "Büro"),
        ];
        let mut created = 0usize;
        for (name, key, room) in samples {
            if !store.find_plant(name).map_err(err)?.is_empty() {
                continue;
            }
            let mut plant = Plant::new(name);
            plant.room = room.to_string();
            if let Some(profile) = store.species_by_key(key).map_err(err)? {
                plant.species_key = Some(profile.key.clone());
                plant.species_display = profile.display_name.clone();
                plant.schedule = profile.default_schedule.clone();
            }
            store.upsert_plant(&plant).map_err(err)?;
            let mut event = WateringEvent::new(plant.id, plant.schedule.amount_ml);
            event.occurred_at = chrono::Utc::now()
                - chrono::Duration::days(i64::from(plant.schedule.interval_days) * 2);
            store.add_event(&event).map_err(err)?;
            created += 1;
        }
        Ok(serde_json::json!({ "created": created }).to_string())
    }
}

// --- OAuth 2.0 PKCE (namespace-level functions) ---------------------------
//
// The platform opens `auth_url` in a system browser, captures the `code`
// from the redirect (after checking `state`) and calls `oauthExchangeCode`.
// The resulting `accessToken` is passed to `sync(provider, token)`.

/// Step 1: build the authorization URL plus the verifier/state to keep.
#[uniffi::export]
pub fn oauth_begin(provider: String, client_id: String, redirect_uri: String) -> FfiResult<String> {
    let kind = ProviderKind::parse(&provider).map_err(err)?;
    let challenge = water_me_oauth::begin(&water_me_oauth::AuthRequest {
        kind,
        client_id: &client_id,
        redirect_uri: &redirect_uri,
    })
    .map_err(err)?;
    to_json(&challenge)
}

/// Step 3: exchange the authorization code for tokens.
#[uniffi::export]
pub fn oauth_exchange_code(
    provider: String,
    client_id: String,
    redirect_uri: String,
    code: String,
    code_verifier: String,
) -> FfiResult<String> {
    let kind = ProviderKind::parse(&provider).map_err(err)?;
    let client = water_me_oauth::OAuthClient::new(Box::new(UreqTransport::new()));
    let token = client
        .exchange_code(
            &water_me_oauth::AuthRequest {
                kind,
                client_id: &client_id,
                redirect_uri: &redirect_uri,
            },
            &code,
            &code_verifier,
        )
        .map_err(err)?;
    to_json(&token)
}

/// Refresh an expired token (persist the newest `refresh_token` returned).
#[uniffi::export]
pub fn oauth_refresh(
    provider: String,
    client_id: String,
    refresh_token: String,
) -> FfiResult<String> {
    let kind = ProviderKind::parse(&provider).map_err(err)?;
    let client = water_me_oauth::OAuthClient::new(Box::new(UreqTransport::new()));
    to_json(
        &client
            .refresh(kind, &client_id, &refresh_token)
            .map_err(err)?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> Arc<WaterMeApp> {
        let path = std::env::temp_dir().join(format!("water-me-ffi-{}.db", uuid::Uuid::new_v4()));
        WaterMeApp::new(path.to_string_lossy().into_owned()).unwrap()
    }

    #[test]
    fn facade_round_trip() {
        let app = app();
        let created: serde_json::Value = serde_json::from_str(
            &app.plant_add(
                "Monstera".into(),
                Some("monstera".into()),
                Some("Wohnzimmer".into()),
                None,
                None,
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(created["name"], "Monstera");

        let plants: serde_json::Value =
            serde_json::from_str(&app.plant_list(false).unwrap()).unwrap();
        assert_eq!(plants.as_array().unwrap().len(), 1);

        app.water("Monstera".into(), Some(400), None).unwrap();
        // Frisch gegossen → nichts fällig.
        let due: serde_json::Value = serde_json::from_str(&app.due().unwrap()).unwrap();
        assert!(due.as_array().unwrap().is_empty());
    }

    #[test]
    fn backup_export_import_is_idempotent() {
        let source = WaterMeApp::in_memory().unwrap();
        source.demo().unwrap();
        let bundle = source.backup_export().unwrap();

        let target = WaterMeApp::in_memory().unwrap();
        let report: serde_json::Value =
            serde_json::from_str(&target.backup_import(bundle.clone()).unwrap()).unwrap();
        assert_eq!(report["plants_added"], 3);
        let again: serde_json::Value =
            serde_json::from_str(&target.backup_import(bundle).unwrap()).unwrap();
        assert_eq!(again["events_duplicate"], 3);
    }

    #[test]
    fn providers_catalog_is_exposed() {
        let app = WaterMeApp::in_memory().unwrap();
        let catalog: serde_json::Value =
            serde_json::from_str(&app.cloud_providers().unwrap()).unwrap();
        assert_eq!(catalog.as_array().unwrap().len(), 6);
    }

    #[test]
    fn oauth_begin_is_exposed_over_ffi() {
        let challenge: serde_json::Value = serde_json::from_str(
            &oauth_begin(
                "google-drive".into(),
                "client-id".into(),
                "de.waterme:/oauth2redirect".into(),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(challenge["provider"], "google-drive");
        assert!(challenge["auth_url"]
            .as_str()
            .unwrap()
            .contains("code_challenge_method=S256"));
        assert!(!challenge["code_verifier"].as_str().unwrap().is_empty());
        assert!(!challenge["state"].as_str().unwrap().is_empty());
    }
}
