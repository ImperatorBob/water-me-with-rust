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

use chrono::Datelike;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use water_me_core::backup::{self, BackupBundle};
use water_me_core::calendar;
use water_me_core::catalog::{self, hardiness, Climate, Language};
use water_me_core::cloud::{self, CloudCredentials, CloudProvider, HttpTransport, ProviderKind};
use water_me_core::collection;
use water_me_core::diary;
use water_me_core::model::{
    LightLevel, Plant, PlantLocation, PotMaterial, Season, SpecialCareKind, SpeciesProfile,
    Substrate, WateringEvent, WateringSchedule, FERTILIZE_TASK_ID,
};
use water_me_core::store::Store;
use water_me_core::symptom;
use water_me_core::sync::SyncEngine;
use water_me_core::warnings;
use water_me_core::watering::{self, WateringInput};
use water_me_http::UreqTransport;

/// Errors crossing the FFI boundary. All Rust errors are flattened into a
/// human-readable message so foreign code has one stable error type.
/// Input for `plant_add`: everything the add dialog collected. A single
/// UniFFI record instead of a dozen separate `Option<...>` parameters — each
/// one of those crosses the FFI as a by-value `RustBuffer` (24 bytes), and
/// more than six of them overflow the 8 AArch64 argument registers. The
/// libffi bundled with JNA (< 3.7.1) then corrupts the spilled arguments
/// (`RustBuffer length exceeds capacity`). A record is serialized into one
/// buffer, so the shim always stays in registers.
#[derive(Debug, Clone, Default, uniffi::Record)]
pub struct NewPlant {
    pub name: String,
    pub species: Option<String>,
    pub room: Option<String>,
    pub interval_days: Option<u32>,
    pub amount_ml: Option<u32>,
    pub fertilizer_interval_days: Option<u32>,
    pub photo_path: Option<String>,
    pub care_notes: Option<String>,
    pub last_watered_at: Option<String>,
    pub last_fertilized_at: Option<String>,
    pub location: Option<String>,
    pub air_conditioned: Option<bool>,
    pub light: Option<String>,
    pub heated_in_winter: Option<bool>,
    pub photo_focus_x: Option<f64>,
    pub photo_focus_y: Option<f64>,
    pub pot_size_cm: Option<u32>,
    pub pot_height_cm: Option<u32>,
    pub pot_material: Option<String>,
    pub drainage: Option<bool>,
    pub substrate: Option<String>,
    // Optional collection fields (#20), hidden unless extra fields are enabled.
    pub location_detail: Option<String>,
    pub barcode: Option<String>,
    pub price: Option<f64>,
    pub acquired_on: Option<String>,
    /// Comma/semicolon-separated tag list.
    pub tags: Option<String>,
    pub notes: Option<String>,
}

/// Changed fields for `plant_update`; `None` means "keep the current value".
/// Same FFI reason as [`NewPlant`]: one record keeps the argument list short.
#[derive(Debug, Clone, Default, uniffi::Record)]
pub struct PlantChanges {
    pub name: Option<String>,
    pub room: Option<String>,
    pub interval_days: Option<u32>,
    pub amount_ml: Option<u32>,
    pub fertilizer_interval_days: Option<u32>,
    pub photo_path: Option<String>,
    pub care_notes: Option<String>,
    pub location: Option<String>,
    pub air_conditioned: Option<bool>,
    pub light: Option<String>,
    pub heated_in_winter: Option<bool>,
    pub photo_focus_x: Option<f64>,
    pub photo_focus_y: Option<f64>,
    pub pot_size_cm: Option<u32>,
    pub pot_height_cm: Option<u32>,
    pub pot_material: Option<String>,
    pub drainage: Option<bool>,
    pub substrate: Option<String>,
    // Optional collection fields (#20): `Some("")` clears text/list fields,
    // `Some(0.0)` clears the price; `None` keeps the stored value.
    pub location_detail: Option<String>,
    pub barcode: Option<String>,
    pub price: Option<f64>,
    pub acquired_on: Option<String>,
    pub tags: Option<String>,
    pub notes: Option<String>,
}

/// Draft for the live watering recommendation in the add/edit dialogs.
#[derive(Debug, Clone, Default, uniffi::Record)]
pub struct WateringDraft {
    pub species: Option<String>,
    pub amount_ml: u32,
    pub pot_diameter_cm: Option<u32>,
    pub pot_height_cm: Option<u32>,
    pub pot_material: Option<String>,
    pub drainage: Option<bool>,
    pub substrate: Option<String>,
}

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
    /// UI language for catalogue text (German by default). A plain setter,
    /// no DB I/O — the platform can call it synchronously at app start.
    language: Mutex<Language>,
}

// Private helpers live in a separate impl block: `#[uniffi::export]` would
// otherwise try to expose them to foreign code.
impl WaterMeApp {
    fn lock(&self) -> FfiResult<MutexGuard<'_, Store>> {
        self.store
            .lock()
            .map_err(|e| err(format!("store lock poisoned: {e}")))
    }

    fn lang(&self) -> FfiResult<Language> {
        Ok(*self
            .language
            .lock()
            .map_err(|e| err(format!("language lock poisoned: {e}")))?)
    }

    fn one_plant_for(&self, store: &Store, needle: &str) -> FfiResult<Plant> {
        Self::one_plant(store, needle, self.lang()?)
    }

    fn not_found(language: Language, needle: &str) -> String {
        match language {
            Language::De => format!("keine Pflanze gefunden für '{needle}'"),
            Language::En => format!("no plant found for '{needle}'"),
            Language::Fr => format!("aucune plante trouvée pour '{needle}'"),
            Language::Es => format!("no se encontró ninguna planta para '{needle}'"),
            Language::Zh => format!("未找到植物 '{needle}'"),
            Language::Tl => format!("walang natagpuang halaman para sa '{needle}'"),
            // UI-only languages have an English catalogue, so their FFI
            // error messages are English too (documented mixed-language tier).
            Language::UiOnly(_) => format!("no plant found for '{needle}'"),
        }
    }

    fn ambiguous(language: Language, count: usize, needle: &str) -> String {
        match language {
            Language::De => format!("mehrdeutig: {count} Treffer für '{needle}'"),
            Language::En => format!("ambiguous: {count} matches for '{needle}'"),
            Language::Fr => format!("ambigu : {count} résultats pour '{needle}'"),
            Language::Es => format!("ambiguo: {count} coincidencias para '{needle}'"),
            Language::Zh => format!("不明确：'{needle}' 有 {count} 个匹配"),
            Language::Tl => format!("hindi malinaw: {count} tugma para sa '{needle}'"),
            Language::UiOnly(_) => format!("ambiguous: {count} matches for '{needle}'"),
        }
    }

    fn one_plant(store: &Store, needle: &str, language: Language) -> FfiResult<Plant> {
        let matches = store.find_plant(needle).map_err(err)?;
        match matches.len() {
            0 => Err(WaterMeError::Generic {
                detail: Self::not_found(language, needle),
            }),
            1 => Ok(matches.into_iter().next().expect("exactly one match")),
            count => Err(WaterMeError::Generic {
                detail: Self::ambiguous(language, count, needle),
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

    fn task_title(kind: SpecialCareKind, custom_name: &str, language: Language) -> String {
        if kind == SpecialCareKind::Custom && !custom_name.trim().is_empty() {
            custom_name.trim().to_string()
        } else {
            catalog::special_care_kind_title(kind, language).to_string()
        }
    }

    fn task_instructions(kind: SpecialCareKind, stored: &str, language: Language) -> String {
        if !stored.trim().is_empty() {
            stored.trim().to_string()
        } else {
            catalog::special_care_instructions(kind, language).to_string()
        }
    }

    /// Parse a comma/semicolon-separated tag string, trimming entries and
    /// dropping case-insensitive duplicates while keeping the first spelling.
    fn parse_tags(value: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for part in value.split([',', ';']) {
            let tag = part.trim();
            if tag.is_empty() {
                continue;
            }
            let lower = tag.to_lowercase();
            if out.iter().any(|existing| existing.to_lowercase() == lower) {
                continue;
            }
            out.push(tag.to_string());
        }
        out
    }

    fn normalize_price(value: f64) -> Option<f64> {
        if value.is_finite() && value > 0.0 {
            Some((value * 100.0).round() / 100.0)
        } else {
            None
        }
    }

    fn parse_optional_date(value: &str, field: &str) -> FfiResult<Option<chrono::NaiveDate>> {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            return Ok(None);
        }
        chrono::NaiveDate::parse_from_str(trimmed, "%Y-%m-%d")
            .map(Some)
            .map_err(|e| WaterMeError::Generic {
                detail: format!("invalid {field} '{value}': {e}"),
            })
    }

    fn plant_json(plant: &Plant, language: Language) -> FfiResult<serde_json::Value> {
        let mut value = serde_json::to_value(plant).map_err(err)?;
        let care = plant.species_key.as_deref().and_then(catalog::find);
        if let Some(care) = care {
            value["toxicity"] = serde_json::json!(care.toxicity.as_str());
            value["toxicity_label"] =
                serde_json::json!(catalog::toxicity_label(care.toxicity, language));
            value["toxicity_note"] =
                serde_json::json!(catalog::toxicity_note(care.toxicity, language));
        } else {
            value["toxicity"] = serde_json::Value::Null;
            value["toxicity_label"] = serde_json::json!("");
            value["toxicity_note"] = serde_json::json!("");
        }
        let base_amount = care
            .map(|entry| entry.amount_ml)
            .unwrap_or(plant.schedule.amount_ml);
        let advice = watering::advice(
            &WateringInput {
                species_key: plant.species_key.as_deref(),
                base_amount_ml: base_amount,
                pot_diameter_cm: plant.pot_size_cm,
                pot_height_cm: plant.pot_height_cm,
                pot_material: plant.pot_material,
                drainage: plant.drainage,
                substrate: plant.substrate,
            },
            language,
        );
        value["watering_advice"] = serde_json::to_value(advice).map_err(err)?;
        Ok(value)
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
            language: Mutex::new(Language::default()),
        }))
    }

    /// In-memory database — handy for tests and previews.
    #[uniffi::constructor]
    pub fn in_memory() -> FfiResult<Arc<Self>> {
        let store = Store::in_memory().map_err(err)?;
        Ok(Arc::new(Self {
            store: Mutex::new(store),
            language: Mutex::new(Language::default()),
        }))
    }

    pub fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }

    // --- Plants -----------------------------------------------------------

    pub fn plant_list(&self, include_archived: bool) -> FfiResult<String> {
        let language = self.lang()?;
        let store = self.lock()?;
        let plants = store.plants(include_archived).map_err(err)?;
        let list: Vec<_> = plants
            .iter()
            .map(|plant| Self::plant_json(plant, language))
            .collect::<FfiResult<Vec<_>>>()?;
        to_json(&list)
    }

    /// Add a plant. When a species key is given, watering/fertilizing
    /// intervals and care notes are auto-filled from the researched catalogue
    /// and adjusted for country + month. Every value can be overridden.
    /// `photo_path` is captured by the app *during* this add flow.
    /// `last_watered_at` / `last_fertilized_at` (`YYYY-MM-DD`) seed append-only
    /// initial events. Missing dates default to "now", so a freshly added
    /// plant starts as if just watered and fertilized instead of being
    /// overdue immediately.
    pub fn plant_add(&self, draft: NewPlant) -> FfiResult<String> {
        let NewPlant {
            name,
            species,
            room,
            interval_days,
            amount_ml,
            fertilizer_interval_days,
            photo_path,
            care_notes,
            last_watered_at,
            last_fertilized_at,
            location,
            air_conditioned,
            light,
            heated_in_winter,
            photo_focus_x,
            photo_focus_y,
            pot_size_cm,
            pot_height_cm,
            pot_material,
            drainage,
            substrate,
            location_detail,
            barcode,
            price,
            acquired_on,
            tags,
            notes,
        } = draft;
        let language = self.lang()?;
        // Validate the optional dates up front: a malformed value must not
        // leave a half-created plant behind.
        let parse_date = |value: String, field: &str| -> FfiResult<chrono::DateTime<chrono::Utc>> {
            let naive = chrono::NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
                .map_err(|e| WaterMeError::Generic {
                    detail: format!("invalid {field} '{value}': {e}"),
                })?
                .and_hms_opt(12, 0, 0)
                .ok_or_else(|| WaterMeError::Generic {
                    detail: format!("invalid {field} '{value}'"),
                })?;
            Ok(naive.and_utc().min(chrono::Utc::now()))
        };
        let initial_watering = match last_watered_at {
            Some(date) => Some(parse_date(date, "last_watered_at")?),
            None => None,
        };
        let initial_fertilizing = match last_fertilized_at {
            Some(date) => Some(parse_date(date, "last_fertilized_at")?),
            None => None,
        };
        let store = self.lock()?;
        let now = chrono::Utc::now();
        let month = now.month();
        let mut plant = Plant::new(&name);
        plant.room = room.unwrap_or_default();
        plant.photo_path = photo_path;
        if let Some(x) = photo_focus_x {
            plant.photo_focus_x = x.clamp(0.0, 1.0);
        }
        if let Some(y) = photo_focus_y {
            plant.photo_focus_y = y.clamp(0.0, 1.0);
        }
        plant.pot_size_cm = pot_size_cm
            .filter(|value| *value >= 3)
            .map(|value| value.min(100));
        plant.pot_height_cm = pot_height_cm
            .filter(|value| *value >= 3)
            .map(|value| value.min(100));
        plant.pot_material = pot_material.as_deref().and_then(PotMaterial::parse);
        plant.drainage = drainage;
        plant.substrate = substrate.as_deref().and_then(Substrate::parse);
        plant.location_detail = location_detail
            .map(|value| value.trim().to_string())
            .unwrap_or_default();
        plant.barcode = barcode
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        plant.price = price.and_then(Self::normalize_price);
        plant.acquired_on = match acquired_on {
            Some(value) => Self::parse_optional_date(&value, "acquired_on")?,
            None => None,
        };
        plant.tags = tags
            .map(|value| Self::parse_tags(&value))
            .unwrap_or_default();
        if let Some(value) = notes {
            plant.notes = value;
        }
        plant.location = location
            .as_deref()
            .and_then(PlantLocation::parse)
            .unwrap_or_default();
        plant.air_conditioned = air_conditioned.unwrap_or(false) && !plant.location.is_outdoor();
        plant.heated_in_winter =
            heated_in_winter.unwrap_or(false) && !plant.location.is_year_round_outdoor();
        // An explicit light wins; otherwise the species fills it in below and
        // the default stays until then.
        let explicit_light = light.as_deref().and_then(LightLevel::parse);
        plant.light = explicit_light.unwrap_or_default();

        if let Some(key) = species {
            match catalog::find(&key) {
                Some(care) => {
                    let text = catalog::localized(care, language);
                    plant.species_key = Some(care.key.to_string());
                    plant.species_display = text.display_name.to_string();
                    if explicit_light.is_none() {
                        plant.light = care.light;
                    }
                    // The four-season profile is the plant's own copy and
                    // depends on where it stands, its light and winter heating.
                    let profile = catalog::PlantClimate::from_plant(&plant);
                    plant.schedule.seasonal_factors = catalog::seasonal_factors_for(care, profile);
                    plant.schedule.base_interval_days = Some(care.watering_interval_days);
                    plant.schedule.amount_ml = care.amount_ml;
                    plant.fertilizer_interval_days = care.fertilizer_interval_days;
                    // Autofill copies are stored in the language at creation
                    // time (like every other overridable plant field). A later
                    // language switch does not rewrite existing plants.
                    plant.care_notes = text.care_notes.to_string();
                    plant.water_quality = care.water_quality;
                    // Special Care defaults are seeded from the researched
                    // species/growth-form rules; deterministic default ids
                    // keep synced devices from creating duplicate tasks.
                    plant.special_care_tasks = catalog::default_special_care_tasks(care);
                }
                None => plant.species_display = key,
            }
        }
        if let Some(days) = interval_days {
            plant.schedule.base_interval_days = Some(days);
        }
        if let Some(ml) = amount_ml {
            plant.schedule.amount_ml = ml;
        }
        if let Some(days) = fertilizer_interval_days {
            plant.fertilizer_interval_days = if days == 0 { None } else { Some(days) };
        }
        if let Some(notes) = care_notes {
            plant.care_notes = notes;
        }
        // `interval_days` is the derived, climate-adjusted value; the stable
        // base lives in `base_interval_days` and is recalculated monthly.
        let climate = store.climate_for(&plant, now).map_err(err)?;
        plant.schedule.interval_days = climate.effective_days(&plant.schedule, month);
        store.upsert_plant(&plant).map_err(err)?;

        // Seed the initial watering event. Missing dates mean "just done":
        // the plant then starts its first cycle now instead of being overdue.
        // A synthetic "now" seed is marked `seeded` so the diary does not
        // pretend the plant was actually watered; an explicit user date is
        // real history and stays visible.
        let mut watering = WateringEvent::new(plant.id, plant.schedule.amount_ml);
        watering.occurred_at = initial_watering.unwrap_or(now);
        watering.seeded = initial_watering.is_none();
        store.add_event(&watering).map_err(err)?;

        // Seed the initial completion for every seeded special-care task at the
        // same start date, so a freshly added plant does not show all tasks as
        // due immediately (append-only, like the watering seed). These are
        // always synthetic baselines (the user did not perform them).
        for task in &plant.special_care_tasks {
            let mut completion = WateringEvent::new(plant.id, 0);
            completion.occurred_at = initial_watering.unwrap_or(now);
            completion.special_care_task_id = Some(task.id.clone());
            completion.special_care_kind = Some(task.kind);
            completion.seeded = true;
            store.add_event(&completion).map_err(err)?;
        }

        // Seed the initial fertilizing event only when the plant actually has
        // a fertilizing cycle (or the user supplied an explicit date). Only
        // the explicit date is a real diary entry.
        if initial_fertilizing.is_some() || plant.fertilizer_interval_days.is_some() {
            let mut fertilizing = WateringEvent::new(plant.id, 0);
            fertilizing.fertilized = true;
            fertilizing.occurred_at = initial_fertilizing.unwrap_or(now);
            fertilizing.seeded = initial_fertilizing.is_none();
            store.add_event(&fertilizing).map_err(err)?;
        }
        to_json(&Self::plant_json(&plant, language)?)
    }

    /// Full researched catalogue with climate-adjusted recommendations.
    /// Text fields follow the language set with `configure_language`; all
    /// care values are language-independent. `location`, `air_conditioned`,
    /// `light` and `heated_in_winter` are the values the add dialog currently
    /// has selected, so the recommendation already matches the plant that is
    /// about to be created.
    pub fn species_catalog(
        &self,
        country: String,
        month: u32,
        location: Option<String>,
        air_conditioned: Option<bool>,
        light: Option<String>,
        heated_in_winter: Option<bool>,
    ) -> FfiResult<String> {
        let profile = catalog::PlantClimate::new(
            location
                .as_deref()
                .and_then(PlantLocation::parse)
                .unwrap_or_default(),
            light
                .as_deref()
                .and_then(LightLevel::parse)
                .unwrap_or_default(),
            heated_in_winter.unwrap_or(false),
        );
        let climate = Climate::for_plant(country, month, profile, air_conditioned.unwrap_or(false));
        let language = self.lang()?;
        let list: Vec<_> = catalog::CATALOG
            .iter()
            .map(|care| {
                let text = catalog::localized(care, language);
                serde_json::json!({
                    "key": care.key,
                    "display_name": text.display_name,
                    "botanical_name": care.botanical_name,
                    "aliases": text.aliases,
                    "light": format!("{:?}", care.light).to_lowercase(),
                    "watering_interval_days": care.watering_interval_days,
                    "amount_ml": care.amount_ml,
                    "recommended_interval_days": climate.effective_interval(care),
                    "spring_days": climate.season_days(care, Season::Spring),
                    "summer_days": climate.season_days(care, Season::Summer),
                    "autumn_days": climate.season_days(care, Season::Autumn),
                    "winter_days": climate.season_days(care, Season::Winter),
                    "fertilizer_interval_days": care.fertilizer_interval_days,
                    "water_quality": format!("{:?}", care.water_quality).to_lowercase(),
                    "care_notes": text.care_notes,
                    "health_signs": text.health_signs,
                    "toxicity": text.toxicity.as_str(),
                    "toxicity_label": text.toxicity_label,
                    "toxicity_note": text.toxicity_note,
                    "season": format!("{:?}", climate.season()).to_lowercase(),
                    "hemisphere": format!("{:?}", climate.hemisphere()).to_lowercase(),
                    "climate_band": format!("{:?}", climate.band()).to_lowercase(),
                    "heat_factor": climate.heat_factor(),
                })
            })
            .collect();
        to_json(&list)
    }

    /// Autocomplete suggestions for the add-plant screen. Matches English
    /// and German names in English mode.
    pub fn species_suggest(&self, query: String) -> FfiResult<String> {
        let language = self.lang()?;
        let list: Vec<_> = catalog::suggest_in(&query, language)
            .iter()
            .map(|care| {
                let text = catalog::localized(care, language);
                serde_json::json!({
                    "key": care.key,
                    "display_name": text.display_name,
                    "botanical_name": care.botanical_name,
                    "aliases": text.aliases,
                    "toxicity": text.toxicity.as_str(),
                    "toxicity_label": text.toxicity_label,
                    "toxicity_note": text.toxicity_note,
                })
            })
            .collect();
        to_json(&list)
    }

    /// Set the UI language (BCP-47-ish: "de", "en-US", "fr", "es",
    /// "zh-Hans", "fil", "pt-BR", "it", ...). Pure setter without DB I/O —
    /// call once at app start. Unknown codes fall back to German, which is
    /// also the default. `ui_only` languages have translated Android UI but
    /// an English catalogue; `supported` lists the fully translated ones.
    pub fn configure_language(&self, language: String) -> FfiResult<String> {
        let resolved = Language::from_code(&language);
        *self
            .language
            .lock()
            .map_err(|e| err(format!("language lock poisoned: {e}")))? = resolved;
        to_json(&serde_json::json!({
            "language": resolved.code(),
            "catalogue_language": match resolved {
                Language::UiOnly(_) => "en",
                other => other.code(),
            },
            "supported": Language::SUPPORTED,
            "ui_only": Language::UI_ONLY,
        }))
    }

    /// Offline symptom guide for common houseplant problems (#14). The guide
    /// is localized with `configure_language` (UI-only languages fall back to
    /// English) and always carries a disclaimer that it is not a diagnosis.
    pub fn symptom_guide(&self) -> FfiResult<String> {
        to_json(&symptom::guide(self.lang()?))
    }

    /// Store the device country (ISO 3166-1 alpha-2) and immediately
    /// recalculate every plant's effective interval (country change).
    pub fn configure_climate(&self, country: String) -> FfiResult<String> {
        let store = self.lock()?;
        let mut settings = store.settings().map_err(err)?;
        settings.country = Some(country.to_uppercase());
        store.set_settings(&settings).map_err(err)?;
        let recalculated = store.refresh_schedules(chrono::Utc::now()).map_err(err)?;
        to_json(&serde_json::json!({
            "country": settings.country,
            "month": chrono::Utc::now().month(),
            "recalculated": recalculated,
            "usda_zone": settings.usda_zone,
            "needs_zone": settings
                .country
                .as_deref()
                .map(hardiness::needs_zone)
                .unwrap_or(false),
        }))
    }

    /// Enable/disable the air-conditioned-room model **for one plant**: with
    /// A/C the heat term is zero, so only the light-driven seasonal profile
    /// changes intervals. A room property, so outdoor plants ignore it.
    /// Recalculates that plant's schedule immediately.
    pub fn configure_plant_air_conditioning(
        &self,
        needle: String,
        enabled: bool,
    ) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let profile = catalog::PlantClimate::from_plant(&plant);
        let updated = store
            .set_plant_profile(plant.id, profile, enabled, chrono::Utc::now())
            .map_err(err)?;
        to_json(&updated)
    }

    /// Mark a plant as standing in a room that is heated in winter: dry
    /// heating air shortens the winter interval. Applies to indoor plants and
    /// to seasonal outdoor plants (which spend the winter inside), never to
    /// year-round outdoor plants.
    pub fn configure_plant_heating(&self, needle: String, enabled: bool) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let mut profile = catalog::PlantClimate::from_plant(&plant);
        profile.heated_in_winter = enabled;
        let updated = store
            .set_plant_profile(plant.id, profile, plant.air_conditioned, chrono::Utc::now())
            .map_err(err)?;
        to_json(&updated)
    }

    /// Change the plant's light level: indoors it is care information, on a
    /// balcony or in the garden it shortens or stretches the watering interval
    /// (full sun dries faster than shade). Recalculates the schedule at once.
    pub fn configure_plant_light(&self, needle: String, light: String) -> FfiResult<String> {
        let parsed = LightLevel::parse(&light).ok_or_else(|| WaterMeError::Generic {
            detail: format!("unknown light level '{light}'"),
        })?;
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let mut profile = catalog::PlantClimate::from_plant(&plant);
        profile.light = parsed;
        let updated = store
            .set_plant_profile(plant.id, profile, plant.air_conditioned, chrono::Utc::now())
            .map_err(err)?;
        to_json(&updated)
    }

    /// Move a plant between indoor, seasonal outdoor and year-round outdoor.
    /// Rewrites its seasonal profile and derived interval immediately, and
    /// reports the frost warning this location implies (if any).
    pub fn configure_plant_location(
        &self,
        needle: String,
        location: String,
        air_conditioned: Option<bool>,
    ) -> FfiResult<String> {
        let parsed = PlantLocation::parse(&location).ok_or_else(|| WaterMeError::Generic {
            detail: format!("unknown location '{location}'"),
        })?;
        let store = self.lock()?;
        let now = chrono::Utc::now();
        let plant = self.one_plant_for(&store, &needle)?;
        let mut profile = catalog::PlantClimate::from_plant(&plant);
        profile.location = parsed;
        if parsed.is_year_round_outdoor() {
            profile.heated_in_winter = false;
        }
        let updated = store
            .set_plant_profile(
                plant.id,
                profile,
                air_conditioned.unwrap_or(plant.air_conditioned),
                now,
            )
            .map_err(err)?;
        let settings = store.settings().map_err(err)?;
        let warning = warnings::outdoor_warning(
            settings.country.as_deref().unwrap_or_default(),
            settings.usda_zone,
            updated.location,
            updated.species_key.as_deref(),
            warnings::age_years(updated.acquired_on, now.date_naive()),
        );
        to_json(&serde_json::json!({
            "plant": updated,
            "warning": warning,
        }))
    }

    /// Store the USDA hardiness zone (3–12) for countries whose climate is too
    /// varied for a single country value (US, CA, AU, CN, RU).
    pub fn configure_usda_zone(&self, zone: Option<u8>) -> FfiResult<String> {
        if let Some(value) = zone {
            if !(hardiness::MIN_ZONE..=hardiness::MAX_ZONE).contains(&value) {
                return Err(WaterMeError::Generic {
                    detail: format!(
                        "usda zone must be {}..={}, got {value}",
                        hardiness::MIN_ZONE,
                        hardiness::MAX_ZONE
                    ),
                });
            }
        }
        let store = self.lock()?;
        let mut settings = store.settings().map_err(err)?;
        settings.usda_zone = zone;
        store.set_settings(&settings).map_err(err)?;
        to_json(&serde_json::json!({
            "usda_zone": zone,
            "needs_zone": settings
                .country
                .as_deref()
                .map(hardiness::needs_zone)
                .unwrap_or(false),
        }))
    }

    /// Start or end the vacation / care pause. `until` is the return date
    /// (`YYYY-MM-DD`, must be in the future): while today is before it no
    /// plants are due, reminders stay quiet and `plant_schedule` clamps due
    /// dates to the return day so everything that fell due is bundled there.
    /// `None` (or an empty string) ends the pause immediately. Plants are not
    /// touched, so `updated_at` and sync stay unaffected.
    pub fn configure_care_pause(&self, until: Option<String>) -> FfiResult<String> {
        let store = self.lock()?;
        let now = chrono::Utc::now();
        let parsed = match until.as_deref().map(str::trim) {
            None | Some("") => None,
            Some(value) => {
                let date = chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|e| {
                    WaterMeError::Generic {
                        detail: format!("invalid care pause date '{value}': {e}"),
                    }
                })?;
                if date <= calendar::local_date(now) {
                    return Err(WaterMeError::Generic {
                        detail: "care pause date must be in the future".to_string(),
                    });
                }
                Some(date)
            }
        };
        store.set_care_pause_until(parsed).map_err(err)?;
        let active = store.active_care_pause(now).map_err(err)?;
        to_json(&serde_json::json!({
            "care_pause_until": active.map(|d| d.to_string()),
            "active": active.is_some(),
        }))
    }

    /// Frost warnings for every year-round outdoor plant: which species do
    /// not survive the typical winter of the configured country (or USDA
    /// zone), and which ones are only at risk while still young. Indoor and
    /// seasonal plants are never warned (they come inside).
    pub fn plant_warnings(&self) -> FfiResult<String> {
        let store = self.lock()?;
        let now = chrono::Utc::now();
        let settings = store.settings().map_err(err)?;
        let country = settings.country.clone().unwrap_or_default();
        let list: Vec<_> = store
            .plants(false)
            .map_err(err)?
            .into_iter()
            .filter_map(|plant| {
                let warning = warnings::outdoor_warning(
                    &country,
                    settings.usda_zone,
                    plant.location,
                    plant.species_key.as_deref(),
                    warnings::age_years(plant.acquired_on, now.date_naive()),
                )?;
                Some(serde_json::json!({
                    "id": plant.id.to_string(),
                    "name": plant.name,
                    "species_key": plant.species_key,
                    "species_display": plant.species_display,
                    "kind": warning.kind.as_str(),
                    "species_min_temp_c": warning.species_min_temp_c,
                    "juvenile_min_temp_c": warning.juvenile_min_temp_c,
                    "country_min_temp_c": warning.country_min_temp_c,
                    "hardiness": warning.hardiness.as_str(),
                }))
            })
            .collect();
        to_json(&serde_json::json!({
            "country": country,
            "usda_zone": settings.usda_zone,
            "needs_zone": hardiness::needs_zone(&country),
            "warnings": list,
        }))
    }

    /// Recalculate all plant intervals for the current country + month.
    /// Call this on app resume to cover month rollovers.
    pub fn refresh_schedules(&self) -> FfiResult<String> {
        let store = self.lock()?;
        let changed = store.refresh_schedules(chrono::Utc::now()).map_err(err)?;
        to_json(&serde_json::json!({ "recalculated": changed }))
    }

    pub fn plant_show(&self, needle: String) -> FfiResult<String> {
        let store = self.lock()?;
        to_json(&self.one_plant_for(&store, &needle)?)
    }

    pub fn plant_archive(&self, needle: String) -> FfiResult<String> {
        let store = self.lock()?;
        let mut plant = self.one_plant_for(&store, &needle)?;
        plant.archived = true;
        plant.touch();
        store.upsert_plant(&plant).map_err(err)?;
        to_json(&plant)
    }

    /// Seed an initial "last fertilized" date (`YYYY-MM-DD`) as an
    /// append-only fertilizing event. Used right after `plant_add` (and can
    /// also correct the history of an existing plant). The event does NOT
    /// count as a watering (`Store::last_watered` skips fertilized events).
    pub fn plant_seed_fertilization(&self, needle: String, date: String) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let naive = chrono::NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d")
            .map_err(|e| WaterMeError::Generic {
                detail: format!("invalid fertilization date '{date}': {e}"),
            })?
            .and_hms_opt(12, 0, 0)
            .ok_or_else(|| WaterMeError::Generic {
                detail: format!("invalid fertilization date '{date}'"),
            })?;
        let mut event = WateringEvent::new(plant.id, 0);
        event.fertilized = true;
        event.occurred_at = naive.and_utc().min(chrono::Utc::now());
        store.add_event(&event).map_err(err)?;
        to_json(&event)
    }

    /// Record a watering at a chosen past date (`YYYY-MM-DD`) for an existing
    /// plant. Append-only, like every event. The next due date / overdue state
    /// (the current cycle) follows from this new last-watered date, and
    /// `refresh_schedules` refreshes the derived `interval_days` as well.
    pub fn plant_record_watering_at(&self, needle: String, date: String) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let naive = chrono::NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d")
            .map_err(|e| WaterMeError::Generic {
                detail: format!("invalid watering date '{date}': {e}"),
            })?
            .and_hms_opt(12, 0, 0)
            .ok_or_else(|| WaterMeError::Generic {
                detail: format!("invalid watering date '{date}'"),
            })?;
        let mut event = WateringEvent::new(plant.id, plant.schedule.amount_ml);
        event.occurred_at = naive.and_utc().min(chrono::Utc::now());
        store.add_event(&event).map_err(err)?;
        // Derived values follow the corrected history.
        store.refresh_schedules(chrono::Utc::now()).map_err(err)?;
        // Recording a real watering cancels a pending snooze.
        store.clear_snooze(plant.id).map_err(err)?;
        to_json(&event)
    }

    /// Next watering date, overdue days, last dates and the fertilizing
    /// window for every active plant. Lets the UI highlight overdue plants in
    /// red, sort by due date, prefill the edit dialog and show the fertilize
    /// button only within `Store::FERTILIZER_LEAD_DAYS` before its due date —
    /// without duplicating the climate formula in Kotlin.
    pub fn plant_schedule(&self) -> FfiResult<String> {
        let language = self.lang()?;
        let store = self.lock()?;
        let now = chrono::Utc::now();
        let settings = store.settings().map_err(err)?;
        let country = settings.country.clone().unwrap_or_default();
        let special_care_enabled = settings.special_care_enabled;
        let pause_until = store.active_care_pause(now).map_err(err)?;
        let mut special_care_due_counts: HashMap<uuid::Uuid, usize> = HashMap::new();
        for item in store.special_care_due(now).map_err(err)? {
            *special_care_due_counts.entry(item.plant_id).or_insert(0) += 1;
        }
        let clamp_pause = |value: chrono::DateTime<chrono::Utc>| match pause_until {
            Some(until) => value.max(calendar::start_of_day(until)),
            None => value,
        };
        let list: Vec<_> = store
            .plants(false)
            .map_err(err)?
            .iter()
            .map(|plant| {
                let last = store.last_watered(plant.id).ok().flatten();
                let last_fed = store.last_fertilized(plant.id).ok().flatten();
                // Each plant has its own climate profile + A/C flag; only the
                // country is a device setting.
                let climate = Climate::for_plant(
                    &country,
                    now.month(),
                    catalog::PlantClimate::from_plant(plant),
                    plant.air_conditioned,
                );
                let days = climate.effective_days(&plant.schedule, now.month());
                let raw_due_at = plant.due_at(last, days, now);
                // During a care pause every due date is clamped to the return
                // day, so the widget/UI show "due on <return date>" and all
                // plants that became due during the absence bundle there.
                let due_at = clamp_pause(raw_due_at);
                // Exact fertilizing due date for the agenda/calendar view;
                // never fertilized -> due now. Clamped to the return day
                // during a care pause just like the watering date.
                let raw_fertilizer_due = plant.fertilizer_due_at(last_fed, now);
                let fertilizer_due_at = raw_fertilizer_due.map(clamp_pause);
                // Fertilizing is rare: only offer the action shortly before
                // (or after) its due date.
                let fertilizer_due_soon = if pause_until.is_some()
                    || !special_care_enabled
                    || plant
                        .fertilizer_snoozed_until
                        .is_some_and(|date| date > calendar::local_date(now))
                {
                    false
                } else {
                    match raw_fertilizer_due {
                        Some(next) => {
                            next <= now + chrono::Duration::days(Store::FERTILIZER_LEAD_DAYS)
                        }
                        None => false,
                    }
                };
                // Special Care tasks for the calendar/agenda: the fertilizing
                // task plus all enabled extra tasks with their next due date
                // (localized titles come from Rust, no catalogue copy in Kotlin).
                let mut care_tasks = Vec::new();
                if special_care_enabled {
                    if let Some(next) = fertilizer_due_at {
                        care_tasks.push(serde_json::json!({
                            "task_id": FERTILIZE_TASK_ID,
                            "kind": SpecialCareKind::Fertilize.as_str(),
                            "name": Self::task_title(SpecialCareKind::Fertilize, "", language),
                            "next_due_at": next.to_rfc3339(),
                            "enabled": true,
                            "is_custom": false,
                        }));
                    }
                    for task in plant
                        .special_care_tasks
                        .iter()
                        .filter(|task| task.enabled && task.kind != SpecialCareKind::Fertilize)
                    {
                        let last_done = store
                            .last_special_care_done(plant.id, &task.id)
                            .ok()
                            .flatten();
                        let next = task.next_due_in(last_done, now, climate.hemisphere());
                        care_tasks.push(serde_json::json!({
                            "task_id": task.id,
                            "kind": task.kind.as_str(),
                            "name": Self::task_title(task.kind, &task.name, language),
                            "next_due_at": clamp_pause(next).to_rfc3339(),
                            "enabled": task.enabled,
                            "is_custom": task.kind == SpecialCareKind::Custom,
                        }));
                    }
                }
                serde_json::json!({
                    "id": plant.id.to_string(),
                    "due_at": due_at.to_rfc3339(),
                    "days_overdue": if pause_until.is_some() {
                        0
                    } else {
                        calendar::days_overdue(due_at, now)
                    },
                    "last_watered_at": last.map(|t| t.to_rfc3339()),
                    "last_fertilized_at": last_fed.map(|t| t.to_rfc3339()),
                    "fertilizer_due_at": fertilizer_due_at.map(|t| t.to_rfc3339()),
                    "snoozed_until": plant.snoozed_until.map(|d| d.to_string()),
                    "location": plant.location.as_str(),
                    "light": plant.light.as_str(),
                    "air_conditioned": plant.air_conditioned,
                    "heated_in_winter": plant.heated_in_winter,
                    "effective_days": days,
                    "fertilizer_due_soon": fertilizer_due_soon,
                    "special_care_enabled": special_care_enabled,
                    "special_care_due_count": special_care_due_counts.get(&plant.id).copied().unwrap_or(0),
                    "special_care_tasks": care_tasks,
                })
            })
            .collect();
        to_json(&list)
    }

    // --- Adaptive interval suggestions ------------------------------------

    /// Plants whose last three waterings drifted in the same direction, as
    /// ready-to-show pop-up proposals. The numbers the dialog shows are
    /// `average_gap_days` (the rhythm actually kept), `current_effective_days`
    /// and `new_effective_days` (what the list shows today / afterwards);
    /// `direction`, `consecutive`, `average_deviation`, `rounded_deviation`
    /// and the base intervals are included for context and testing.
    /// Proposals the user already declined for that exact value are omitted,
    /// so the app does not nag.
    pub fn plant_trends(&self) -> FfiResult<String> {
        let store = self.lock()?;
        let now = chrono::Utc::now();
        let mut list = Vec::new();
        for plant in store.plants(false).map_err(err)? {
            let Some(trend) = store.interval_trend(plant.id).map_err(err)? else {
                continue;
            };
            if plant.trend_dismissed_days == Some(trend.suggested_base_days) {
                continue;
            }
            // What the plant list will show once the suggestion is accepted.
            let climate = store.climate_for(&plant, now).map_err(err)?;
            let mut proposed = plant.schedule.clone();
            proposed.base_interval_days = Some(trend.suggested_base_days);
            let new_effective = climate.effective_days(&proposed, now.month());
            list.push(serde_json::json!({
                "id": plant.id.to_string(),
                "name": plant.name,
                "direction": trend.direction.as_str(),
                "consecutive": trend.consecutive,
                "average_deviation": trend.average_deviation,
                "rounded_deviation": trend.rounded_deviation,
                "average_gap_days": trend.average_gap_days,
                "current_effective_days": plant.schedule.interval_days,
                "new_effective_days": new_effective,
                "current_base_days": trend.current_base_days,
                "suggested_base_days": trend.suggested_base_days,
            }));
        }
        to_json(&list)
    }

    /// Accept the proposal for one plant: the freshly recomputed suggestion
    /// becomes the new base interval and the derived `interval_days` follows
    /// the current climate. Recomputed in Rust so the client cannot send an
    /// arbitrary interval.
    pub fn plant_apply_trend(&self, needle: String) -> FfiResult<String> {
        let store = self.lock()?;
        let mut plant = self.one_plant_for(&store, &needle)?;
        let trend = store
            .interval_trend(plant.id)
            .map_err(err)?
            .ok_or_else(|| WaterMeError::Generic {
                detail: format!("kein Intervall-Vorschlag für '{}'", plant.name),
            })?;
        plant.schedule.base_interval_days = Some(trend.suggested_base_days);
        let now = chrono::Utc::now();
        let climate = store.climate_for(&plant, now).map_err(err)?;
        plant.schedule.interval_days = climate.effective_days(&plant.schedule, now.month());
        plant.trend_dismissed_days = None;
        // The waterings that led to this suggestion are now reflected in the
        // new interval; excluding them keeps the app from immediately asking
        // for the opposite adjustment.
        plant.trend_baseline_at = Some(now);
        plant.touch();
        store.upsert_plant(&plant).map_err(err)?;
        to_json(&plant)
    }

    /// Decline the proposal for this exact value (a different suggestion
    /// still asks later).
    pub fn plant_dismiss_trend(&self, needle: String) -> FfiResult<String> {
        let store = self.lock()?;
        let mut plant = self.one_plant_for(&store, &needle)?;
        let trend = store
            .interval_trend(plant.id)
            .map_err(err)?
            .ok_or_else(|| WaterMeError::Generic {
                detail: format!("kein Intervall-Vorschlag für '{}'", plant.name),
            })?;
        plant.trend_dismissed_days = Some(trend.suggested_base_days);
        plant.touch();
        store.upsert_plant(&plant).map_err(err)?;
        to_json(&plant)
    }

    /// Edit an existing plant. Only supplied fields change: `None` keeps the
    /// current value, an empty string clears a text field, `0` removes the
    /// fertilizing interval. `touch()` keeps Last-Write-Wins correct.
    #[allow(clippy::too_many_arguments)]
    pub fn plant_update(&self, needle: String, changes: PlantChanges) -> FfiResult<String> {
        let PlantChanges {
            name,
            room,
            interval_days,
            amount_ml,
            fertilizer_interval_days,
            photo_path,
            care_notes,
            location,
            air_conditioned,
            light,
            heated_in_winter,
            photo_focus_x,
            photo_focus_y,
            pot_size_cm,
            pot_height_cm,
            pot_material,
            drainage,
            substrate,
            location_detail,
            barcode,
            price,
            acquired_on,
            tags,
            notes,
        } = changes;
        let store = self.lock()?;
        let mut plant = self.one_plant_for(&store, &needle)?;
        let mut profile_changed = false;
        if let Some(value) = name {
            if !value.trim().is_empty() {
                plant.name = value.trim().to_string();
            }
        }
        if let Some(value) = room {
            plant.room = value;
        }
        if let Some(days) = interval_days {
            plant.schedule.base_interval_days = Some(days);
        }
        if let Some(ml) = amount_ml {
            plant.schedule.amount_ml = ml;
        }
        if let Some(days) = fertilizer_interval_days {
            plant.fertilizer_interval_days = if days == 0 { None } else { Some(days) };
        }
        if let Some(path) = photo_path {
            plant.photo_path = if path.is_empty() { None } else { Some(path) };
        }
        if let Some(x) = photo_focus_x {
            plant.photo_focus_x = x.clamp(0.0, 1.0);
        }
        if let Some(y) = photo_focus_y {
            plant.photo_focus_y = y.clamp(0.0, 1.0);
        }
        if let Some(value) = pot_size_cm {
            plant.pot_size_cm = if value == 0 {
                None
            } else {
                Some(value.clamp(3, 100))
            };
        }
        if let Some(value) = pot_height_cm {
            plant.pot_height_cm = if value == 0 {
                None
            } else {
                Some(value.clamp(3, 100))
            };
        }
        if let Some(value) = pot_material {
            plant.pot_material = if value.trim().is_empty() {
                None
            } else {
                PotMaterial::parse(&value)
            };
        }
        if let Some(value) = drainage {
            plant.drainage = Some(value);
        }
        if let Some(value) = substrate {
            plant.substrate = if value.trim().is_empty() {
                None
            } else {
                Substrate::parse(&value)
            };
        }
        if let Some(notes) = care_notes {
            plant.care_notes = notes;
        }
        if let Some(value) = location_detail {
            plant.location_detail = value.trim().to_string();
        }
        if let Some(value) = barcode {
            let trimmed = value.trim();
            plant.barcode = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        }
        if let Some(value) = price {
            plant.price = Self::normalize_price(value);
        }
        if let Some(value) = acquired_on {
            plant.acquired_on = Self::parse_optional_date(&value, "acquired_on")?;
        }
        if let Some(value) = tags {
            plant.tags = Self::parse_tags(&value);
        }
        if let Some(value) = notes {
            plant.notes = value;
        }
        if let Some(value) = location {
            if let Some(parsed) = PlantLocation::parse(&value) {
                if parsed != plant.location {
                    plant.location = parsed;
                    profile_changed = true;
                }
            }
        }
        if let Some(value) = light {
            if let Some(parsed) = LightLevel::parse(&value) {
                if parsed != plant.light {
                    plant.light = parsed;
                    profile_changed = true;
                }
            }
        }
        if let Some(enabled) = heated_in_winter {
            let normalized = enabled && !plant.location.is_year_round_outdoor();
            if normalized != plant.heated_in_winter {
                plant.heated_in_winter = normalized;
                profile_changed = true;
            }
        }
        if let Some(enabled) = air_conditioned {
            plant.air_conditioned = enabled && !plant.location.is_outdoor();
        } else if plant.location.is_outdoor() {
            plant.air_conditioned = false;
        }
        if plant.location.is_year_round_outdoor() {
            plant.heated_in_winter = false;
        }
        if profile_changed {
            if let Some(care) = plant.species_key.as_deref().and_then(catalog::find) {
                let profile = catalog::PlantClimate::from_plant(&plant);
                plant.schedule.seasonal_factors = catalog::seasonal_factors_for(care, profile);
            }
        }
        // `interval_days` is derived; recompute from the (possibly new) base.
        let now = chrono::Utc::now();
        let climate = store.climate_for(&plant, now).map_err(err)?;
        plant.schedule.interval_days = climate.effective_days(&plant.schedule, now.month());
        plant.touch();
        store.upsert_plant(&plant).map_err(err)?;
        to_json(&plant)
    }

    /// Remove a plant from the list. Soft delete (archive): events stay
    /// append-only and the plant remains in backups/sync, but `plant_list`
    /// no longer shows it. A hard delete would break LWW sync.
    pub fn plant_remove(&self, needle: String) -> FfiResult<String> {
        let store = self.lock()?;
        let mut plant = self.one_plant_for(&store, &needle)?;
        plant.archived = true;
        plant.touch();
        store.upsert_plant(&plant).map_err(err)?;
        to_json(&plant)
    }

    /// Live watering recommendation for a draft (add/edit dialogs) or stored
    /// fields: species amount scaled by approximate pot volume plus method,
    /// waterlogging risk and localized hints. Orientation only; user-overridable.
    pub fn watering_advice(&self, draft: WateringDraft) -> FfiResult<String> {
        let language = self.lang()?;
        let care = draft.species.as_deref().and_then(catalog::find);
        let base_amount = care.map(|entry| entry.amount_ml).unwrap_or(draft.amount_ml);
        let advice = watering::advice(
            &WateringInput {
                species_key: draft.species.as_deref(),
                base_amount_ml: base_amount,
                pot_diameter_cm: draft.pot_diameter_cm,
                pot_height_cm: draft.pot_height_cm,
                pot_material: draft.pot_material.as_deref().and_then(PotMaterial::parse),
                drainage: draft.drainage,
                substrate: draft.substrate.as_deref().and_then(Substrate::parse),
            },
            language,
        );
        to_json(&advice)
    }

    // --- Watering ---------------------------------------------------------

    pub fn water(
        &self,
        needle: String,
        amount_ml: Option<u32>,
        notes: Option<String>,
    ) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let mut event = WateringEvent::new(plant.id, amount_ml.unwrap_or(plant.schedule.amount_ml));
        event.notes = notes.unwrap_or_default();
        store.add_event(&event).map_err(err)?;
        // A real watering starts the cycle over, so a pending snooze is gone.
        store.clear_snooze(plant.id).map_err(err)?;
        to_json(&event)
    }

    /// Postpone the next watering by 1-10 days ("the soil is still wet").
    /// Records no watering: `last_watered_at` stays untouched, only the due
    /// date moves. `plant_schedule` reports the new dates immediately.
    pub fn plant_snooze(&self, needle: String, days: u32) -> FfiResult<String> {
        if !(Store::SNOOZE_MIN_DAYS..=Store::SNOOZE_MAX_DAYS).contains(&days) {
            return Err(WaterMeError::Generic {
                detail: format!(
                    "snooze days must be {}..={}, got {days}",
                    Store::SNOOZE_MIN_DAYS,
                    Store::SNOOZE_MAX_DAYS
                ),
            });
        }
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let plant = store
            .snooze(plant.id, days, chrono::Utc::now())
            .map_err(err)?;
        to_json(&plant)
    }

    /// Record a fertilizing event (advances the fertilizer reminder) and clear
    /// a pending "remind me later" snooze for the fertilizing task.
    pub fn fertilize(&self, needle: String, notes: Option<String>) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let event = store
            .complete_special_care(plant.id, FERTILIZE_TASK_ID, &notes.unwrap_or_default())
            .map_err(err)?;
        to_json(&event)
    }

    // --- Special Care ------------------------------------------------------

    /// Device-local switch: `false` = watering-only mode (Special Care never
    /// appears, including the former standalone fertilizing button).
    pub fn configure_special_care(&self, enabled: bool) -> FfiResult<String> {
        let store = self.lock()?;
        let settings = store.set_special_care_enabled(enabled).map_err(err)?;
        let due = if settings.special_care_enabled {
            store
                .special_care_due(chrono::Utc::now())
                .map_err(err)?
                .len()
        } else {
            0
        };
        to_json(&serde_json::json!({
            "special_care_enabled": settings.special_care_enabled,
            "due": due,
        }))
    }

    // --- Plant diary (#15) -------------------------------------------------

    /// Device-local switch for the plant diary (default off because photos
    /// increase storage and sync bandwidth).
    pub fn configure_diary(&self, enabled: bool) -> FfiResult<String> {
        let store = self.lock()?;
        let settings = store.set_diary_enabled(enabled).map_err(err)?;
        to_json(&serde_json::json!({
            "diary_enabled": settings.diary_enabled,
        }))
    }

    // --- Optional collection fields, stats and CSV export (#20) ------------

    /// Device-local switch for the optional collection fields (exact
    /// location, barcode, price, purchase date, tags, notes) and the
    /// statistics button. Off by default; stored data is never deleted when
    /// the switch is turned off.
    pub fn configure_extra_fields(&self, enabled: bool) -> FfiResult<String> {
        let store = self.lock()?;
        let settings = store.set_extra_fields_enabled(enabled).map_err(err)?;
        to_json(&serde_json::json!({
            "extra_fields_enabled": settings.extra_fields_enabled,
        }))
    }

    /// Collection statistics for the overview dialog: counts, rooms, due and
    /// overdue plants, next waterings, prices, barcodes, tags, species and
    /// purchase dates. Read-only and purely local.
    pub fn collection_stats(&self) -> FfiResult<String> {
        let store = self.lock()?;
        let value = collection::stats(&store, chrono::Utc::now()).map_err(err)?;
        to_json(&value)
    }

    /// CSV export of all active plants (UTF-8 BOM, semicolon separator, CRLF)
    /// for spreadsheet programs. Written through the platform SAF picker.
    pub fn export_plants_csv(&self) -> FfiResult<String> {
        let store = self.lock()?;
        collection::plants_csv(&store, chrono::Utc::now()).map_err(err)
    }

    /// Complete diary view of one plant: localized timeline entries written
    /// from the plant's perspective (all Special Care completions + the last
    /// five waterings + photo additions) and the photo gallery (profile photo
    /// first, max. 10 photos).
    pub fn plant_diary(&self, needle: String) -> FfiResult<String> {
        let language = self.lang()?;
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let settings = store.settings().map_err(err)?;
        let special = store.special_care_events(plant.id).map_err(err)?;
        let waterings = store.watering_events(plant.id).map_err(err)?;
        let view = diary::view(
            &plant,
            &special,
            &waterings,
            language,
            settings.diary_enabled,
        );
        to_json(&view)
    }

    /// Add one diary photo (max. 10 visible photos per plant, profile photo
    /// included). Returns the updated plant JSON.
    pub fn plant_diary_add_photo(&self, needle: String, path: String) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let plant = store.add_diary_photo(plant.id, &path).map_err(err)?;
        to_json(&plant)
    }

    /// Delete a diary photo. `photo_id = "profile"` deletes the current
    /// profile photo; the app asks for confirmation before calling this.
    pub fn plant_diary_remove_photo(&self, needle: String, photo_id: String) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let plant = store.remove_diary_photo(plant.id, &photo_id).map_err(err)?;
        to_json(&plant)
    }

    /// Make one diary photo the plant's profile photo (the previous profile
    /// photo is kept in the diary).
    pub fn plant_diary_set_profile_photo(
        &self,
        needle: String,
        photo_id: String,
    ) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let plant = store
            .set_diary_profile_photo(plant.id, &photo_id)
            .map_err(err)?;
        to_json(&plant)
    }

    /// All currently due special-care tasks across active plants, sorted by
    /// due date. Empty in watering-only mode and during a care pause. Titles
    /// and instructions are localized by the Rust catalogue.
    pub fn special_care_due(&self) -> FfiResult<String> {
        let language = self.lang()?;
        let store = self.lock()?;
        let now = chrono::Utc::now();
        let list: Vec<_> = store
            .special_care_due(now)
            .map_err(err)?
            .into_iter()
            .map(|item| {
                serde_json::json!({
                    "plant_id": item.plant_id.to_string(),
                    "plant_name": item.plant_name,
                    "room": item.room,
                    "task_id": item.task_id,
                    "kind": item.kind.as_str(),
                    "name": Self::task_title(item.kind, &item.custom_name, language),
                    "instructions": Self::task_instructions(item.kind, &item.stored_instructions, language),
                    "custom_name": item.custom_name,
                    "due_at": item.due_at.to_rfc3339(),
                    "last_done_at": item.last_done_at.map(|t| t.to_rfc3339()),
                    "days_overdue": item.days_overdue,
                    "effective_days": item.effective_days,
                    "snoozed_until": item.snoozed_until.map(|d| d.to_string()),
                    "is_custom": item.kind == SpecialCareKind::Custom,
                })
            })
            .collect();
        to_json(&list)
    }

    /// Complete one care task: `task_id = "fertilize"` records the existing
    /// fertilizing event, any other id records an append-only special-care
    /// completion with `special_care_task_id`/`special_care_kind`.
    pub fn special_care_complete(
        &self,
        needle: String,
        task_id: String,
        notes: Option<String>,
    ) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let event = store
            .complete_special_care(plant.id, &task_id, &notes.unwrap_or_default())
            .map_err(err)?;
        to_json(&event)
    }

    /// "Später erinnern": postpone one task by 1-10 days without recording it
    /// as done.
    pub fn special_care_snooze(
        &self,
        needle: String,
        task_id: String,
        days: u32,
    ) -> FfiResult<String> {
        if !(Store::SNOOZE_MIN_DAYS..=Store::SNOOZE_MAX_DAYS).contains(&days) {
            return Err(WaterMeError::Generic {
                detail: format!(
                    "snooze days must be {}..={}, got {days}",
                    Store::SNOOZE_MIN_DAYS,
                    Store::SNOOZE_MAX_DAYS
                ),
            });
        }
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let plant = store
            .snooze_special_care(plant.id, &task_id, days, chrono::Utc::now())
            .map_err(err)?;
        to_json(&plant)
    }

    /// All care tasks of one plant (including disabled ones and the
    /// fertilizing cycle as `"fertilize"`), with localized titles/instructions
    /// and Rust-computed due dates for the edit/task-management UI.
    pub fn special_care_tasks(&self, needle: String) -> FfiResult<String> {
        let language = self.lang()?;
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let now = chrono::Utc::now();
        let settings = store.settings().map_err(err)?;
        let pause_until = store.active_care_pause(now).map_err(err)?;
        let climate = store.climate_for(&plant, now).map_err(err)?;
        let hemisphere = climate.hemisphere();
        let clamp_pause = |value: chrono::DateTime<chrono::Utc>| match pause_until {
            Some(until) => value.max(calendar::start_of_day(until)),
            None => value,
        };
        let mut tasks = Vec::new();
        if let Some(interval) = plant.fertilizer_interval_days {
            let last = store.last_fertilized(plant.id).map_err(err)?;
            let raw_next = plant.fertilizer_due_at(last, now).unwrap_or(now);
            let due = pause_until.is_none()
                && raw_next <= now + chrono::Duration::days(Store::FERTILIZER_LEAD_DAYS);
            tasks.push(serde_json::json!({
                "task_id": FERTILIZE_TASK_ID,
                "kind": SpecialCareKind::Fertilize.as_str(),
                "name": Self::task_title(SpecialCareKind::Fertilize, "", language),
                "instructions": Self::task_instructions(SpecialCareKind::Fertilize, "", language),
                "custom_name": "",
                "stored_name": "",
                "stored_instructions": "",
                "interval_days": interval,
                "effective_days": interval,
                "last_done_at": last.map(|t| t.to_rfc3339()),
                "next_due_at": clamp_pause(raw_next).to_rfc3339(),
                "due": due,
                "days_overdue": if pause_until.is_some() {
                    0
                } else {
                    calendar::days_overdue(raw_next, now)
                },
                "enabled": true,
                "builtin": true,
                "is_custom": false,
                "snoozed_until": plant.fertilizer_snoozed_until.map(|d| d.to_string()),
            }));
        }
        for task in &plant.special_care_tasks {
            let last = store
                .last_special_care_done(plant.id, &task.id)
                .map_err(err)?;
            let raw_next = task.next_due_in(last, now, hemisphere);
            let due = pause_until.is_none() && task.enabled && raw_next <= now;
            tasks.push(serde_json::json!({
                "task_id": task.id,
                "kind": task.kind.as_str(),
                "name": Self::task_title(task.kind, &task.name, language),
                "instructions": Self::task_instructions(task.kind, &task.instructions, language),
                "custom_name": task.name,
                "stored_name": task.name,
                "stored_instructions": task.instructions,
                "interval_days": task.interval_days,
                "effective_days": task.effective_interval_days_in(now.month(), hemisphere),
                "last_done_at": last.map(|t| t.to_rfc3339()),
                "next_due_at": clamp_pause(raw_next).to_rfc3339(),
                "due": due,
                "days_overdue": if pause_until.is_some() {
                    0
                } else {
                    calendar::days_overdue(raw_next, now)
                },
                "enabled": task.enabled,
                "builtin": task.kind.is_builtin(),
                "is_custom": task.kind == SpecialCareKind::Custom,
                "snoozed_until": task.snoozed_until.map(|d| d.to_string()),
            }));
        }
        to_json(&serde_json::json!({
            "plant_id": plant.id.to_string(),
            "name": plant.name,
            "special_care_enabled": settings.special_care_enabled,
            "tasks": tasks,
        }))
    }

    /// Localized titles of the task kinds that can be added to a plant (all
    /// built-in kinds plus `custom`), so the Android task editor never has to
    /// hard-code UI text for them.
    pub fn special_care_kinds(&self) -> FfiResult<String> {
        let language = self.lang()?;
        let kinds = [
            SpecialCareKind::LeafCleaning,
            SpecialCareKind::Misting,
            SpecialCareKind::Rotating,
            SpecialCareKind::Pruning,
            SpecialCareKind::PestControl,
            SpecialCareKind::Repotting,
            SpecialCareKind::Custom,
        ];
        let list: Vec<_> = kinds
            .into_iter()
            .map(|kind| {
                let default_interval_days = match kind {
                    SpecialCareKind::Misting => 7,
                    // Repotting is usually done every 1-3 years in spring.
                    SpecialCareKind::Repotting => 730,
                    _ => 14,
                };
                serde_json::json!({
                    "kind": kind.as_str(),
                    "name": catalog::special_care_kind_title(kind, language),
                    "default_interval_days": default_interval_days,
                })
            })
            .collect();
        to_json(&list)
    }

    /// Add an extra built-in task or a custom task to a plant.
    pub fn special_care_add_task(
        &self,
        needle: String,
        name: String,
        kind: String,
        interval_days: u32,
        instructions: String,
    ) -> FfiResult<String> {
        let kind = SpecialCareKind::parse(&kind).ok_or_else(|| WaterMeError::Generic {
            detail: format!("unknown care task kind '{kind}'"),
        })?;
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let plant = store
            .add_special_care_task(plant.id, kind, &name, interval_days, &instructions)
            .map_err(err)?;
        to_json(&plant)
    }

    /// Update a task's interval/enabled state and custom name/instructions.
    pub fn special_care_update_task(
        &self,
        needle: String,
        task_id: String,
        name: String,
        interval_days: u32,
        instructions: String,
        enabled: bool,
    ) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let plant = store
            .update_special_care_task(
                plant.id,
                &task_id,
                &name,
                interval_days,
                &instructions,
                enabled,
            )
            .map_err(err)?;
        to_json(&plant)
    }

    /// Remove one extra care task (append-only history events stay).
    pub fn special_care_remove_task(&self, needle: String, task_id: String) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
        let plant = store
            .remove_special_care_task(plant.id, &task_id)
            .map_err(err)?;
        to_json(&plant)
    }

    pub fn due(&self) -> FfiResult<String> {
        let store = self.lock()?;
        to_json(&store.due(chrono::Utc::now()).map_err(err)?)
    }

    pub fn history(&self, needle: String, limit: u32) -> FfiResult<String> {
        let store = self.lock()?;
        let plant = self.one_plant_for(&store, &needle)?;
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
        let now = chrono::Utc::now();
        // Global stat only: the season/heat numbers describe an indoor room
        // without A/C. Anything per plant (intervals, due dates) must go
        // through `Store::climate_for(&plant, now)` instead.
        let climate = store.climate_at(now).map_err(err)?;
        let plants = store.plants(false).map_err(err)?;
        let care_pause = store.active_care_pause(now).map_err(err)?;
        to_json(&serde_json::json!({
            "plants": plants.len(),
            "events": store.all_events().map_err(err)?.len(),
            "species": store.species().map_err(err)?.len(),
            "due": store.due(now).map_err(err)?.len(),
            "fertilizer_due": store.fertilizer_due(now).map_err(err)?.len(),
            "special_care_enabled": settings.special_care_enabled,
            "special_care_due": store.special_care_due(now).map_err(err)?.len(),
            "diary_enabled": settings.diary_enabled,
            "extra_fields_enabled": settings.extra_fields_enabled,
            "care_pause_until": care_pause.map(|d| d.to_string()),
            "country": settings.country,
            "usda_zone": settings.usda_zone,
            "needs_zone": settings
                .country
                .as_deref()
                .map(hardiness::needs_zone)
                .unwrap_or(false),
            "month": chrono::Utc::now().month(),
            "season": format!("{:?}", climate.season()).to_lowercase(),
            "heat_factor": climate.heat_factor(),
            "outdoor_year_round": plants
                .iter()
                .filter(|p| p.location.is_year_round_outdoor())
                .count(),
            "air_conditioned_plants": plants.iter().filter(|p| p.air_conditioned).count(),
            "device_id": settings.device_id,
            "last_sync_at": settings.last_sync_at,
            "schema_version": store.schema_version(),
        }))
    }

    /// Seed a few example plants (idempotent).
    pub fn demo(&self) -> FfiResult<String> {
        let language = self.lang()?;
        let store = self.lock()?;
        let samples = [
            ("Monstera", "monstera", "Wohnzimmer", PlantLocation::Indoor),
            (
                "Bogenhanf",
                "sansevieria",
                "Schlafzimmer",
                PlantLocation::Indoor,
            ),
            ("Gummibaum", "ficus", "Büro", PlantLocation::Indoor),
            // A balcony plant so the demo also shows the outdoor profile and
            // the frost hint for a tender species.
            (
                "Balkonmonstera",
                "monstera",
                "Balkon",
                PlantLocation::OutdoorSeasonal,
            ),
        ];
        let mut created = 0usize;
        for (name, key, room, location) in samples {
            if !store.find_plant(name).map_err(err)?.is_empty() {
                continue;
            }
            let mut plant = Plant::new(name);
            plant.room = room.to_string();
            plant.location = location;
            if let Some(care) = catalog::find(key) {
                let text = catalog::localized(care, language);
                plant.species_key = Some(care.key.to_string());
                plant.species_display = text.display_name.to_string();
                plant.light = care.light;
                plant.schedule.base_interval_days = Some(care.watering_interval_days);
                plant.schedule.amount_ml = care.amount_ml;
                // The seasonal profile follows the plant's profile (outdoor
                // plants get evaporation/rest and light factors).
                let profile = catalog::PlantClimate::from_plant(&plant);
                plant.schedule.seasonal_factors = catalog::seasonal_factors_for(care, profile);
                plant.fertilizer_interval_days = care.fertilizer_interval_days;
                plant.care_notes = text.care_notes.to_string();
                plant.water_quality = care.water_quality;
                let now = chrono::Utc::now();
                let climate = store.climate_for(&plant, now).map_err(err)?;
                plant.schedule.interval_days = climate.effective_days(&plant.schedule, now.month());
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

    /// Guard against the AArch64 argument-register limit (JNA/libffi bug).
    ///
    /// Every `String`/`Option<...>` FFI argument is a 24-byte `RustBuffer`
    /// passed by value. AArch64 has eight argument registers (x0–x7): one is
    /// the handle, one the status pointer, so a shim with more than six
    /// buffers spills them onto the stack. The libffi bundled with JNA
    /// (< 3.7.1) under-budgets that argument slab and corrupts the spilled
    /// buffers ("RustBuffer length exceeds capacity"). Wide inputs belong in a
    /// `uniffi::Record` (like `NewPlant`). Checked on the generated Kotlin
    /// bindings, so it also covers functions added later.
    #[test]
    fn ffi_shims_stay_within_eight_arguments() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../bindings/kotlin/uniffi/water_me_ffi/water_me_ffi.kt");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
            panic!(
                "cannot read {}: {e} (run scripts/generate-bindings.ps1)",
                path.display()
            )
        });
        let marker = "external fun uniffi_water_me_ffi_fn_";
        let mut checked = 0usize;
        let mut rest = text.as_str();
        while let Some(pos) = rest.find(marker) {
            rest = &rest[pos + marker.len()..];
            let name_end = rest.find('(').expect("malformed shim signature");
            let name = &rest[..name_end];
            let after = &rest[name_end + 1..];
            let close = after.find(')').expect("unclosed shim signature");
            let params = after[..close]
                .split(',')
                .map(str::trim)
                .filter(|param| !param.is_empty())
                .count();
            assert!(
                params <= 8,
                "FFI shim {name} takes {params} arguments (limit 8 on AArch64); \
                 pack the inputs into a uniffi::Record"
            );
            checked += 1;
        }
        assert!(
            checked >= 30,
            "did not find the generated shims (found {checked})"
        );
    }

    #[test]
    fn facade_round_trip() {
        let app = app();
        let created: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Monstera".into(),
                species: Some("monstera".into()),
                room: Some("Wohnzimmer".into()),
                ..Default::default()
            })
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
        assert_eq!(report["plants_added"], 4);
        let again: serde_json::Value =
            serde_json::from_str(&target.backup_import(bundle).unwrap()).unwrap();
        assert_eq!(again["events_duplicate"], 4);
    }

    #[test]
    fn providers_catalog_is_exposed() {
        let app = WaterMeApp::in_memory().unwrap();
        let catalog: serde_json::Value =
            serde_json::from_str(&app.cloud_providers().unwrap()).unwrap();
        assert_eq!(catalog.as_array().unwrap().len(), 6);
    }

    #[test]
    fn species_catalog_autofill_and_suggestions() {
        let app = WaterMeApp::in_memory().unwrap();
        let catalog: serde_json::Value = serde_json::from_str(
            &app.species_catalog("DE".into(), 12, None, None, None, None)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(catalog.as_array().unwrap().len(), 201);
        let entries = catalog.as_array().unwrap();
        let monstera = entries
            .iter()
            .find(|entry| entry["key"] == "monstera")
            .unwrap();
        assert_eq!(monstera["toxicity"], "toxic");
        assert!(monstera["toxicity_label"]
            .as_str()
            .unwrap()
            .contains("Giftig"));
        assert!(!monstera["toxicity_note"].as_str().unwrap().is_empty());
        let spider = entries
            .iter()
            .find(|entry| entry["key"] == "spider-plant")
            .unwrap();
        assert_eq!(spider["toxicity"], "non_toxic");
        assert_eq!(spider["toxicity_label"], "Ungiftig");
        let new_species = entries
            .iter()
            .find(|entry| entry["key"] == "phlebodium-aureum")
            .unwrap();
        assert_eq!(new_species["toxicity"], "non_toxic");
        let winter = catalog[0]["recommended_interval_days"].as_u64().unwrap();
        let catalog_summer: serde_json::Value = serde_json::from_str(
            &app.species_catalog("DE".into(), 7, None, None, None, None)
                .unwrap(),
        )
        .unwrap();
        assert!(
            catalog_summer[0]["recommended_interval_days"]
                .as_u64()
                .unwrap()
                < winter
        );

        let plant: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Bogenhanf".into(),
                species: Some("sansevieria".into()),
                room: Some("Wohnzimmer".into()),
                photo_path: Some("/photos/1.jpg".into()),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(plant["species_key"], "sansevieria");
        assert_eq!(plant["water_quality"], "distilled");
        assert_eq!(plant["photo_path"], "/photos/1.jpg");
        assert_eq!(plant["photo_focus_x"], 0.5);
        assert_eq!(plant["photo_focus_y"], 0.5);
        assert!(plant["fertilizer_interval_days"].as_u64().is_some());
        assert!(plant["care_notes"].as_str().unwrap().len() > 40);
        assert_eq!(
            plant["schedule"]["base_interval_days"].as_u64().unwrap(),
            21,
            "the stable base comes from the catalogue"
        );
        assert_eq!(
            plant["schedule"]["seasonal_factors"]
                .as_array()
                .unwrap()
                .len(),
            4
        );

        let listed: serde_json::Value =
            serde_json::from_str(&app.plant_list(false).unwrap()).unwrap();
        assert_eq!(listed[0]["toxicity"], "mildly_toxic");
        assert!(listed[0]["toxicity_label"]
            .as_str()
            .unwrap()
            .contains("Leicht"));
        assert!(!listed[0]["toxicity_note"].as_str().unwrap().is_empty());

        let suggestions: serde_json::Value =
            serde_json::from_str(&app.species_suggest("bogen".into()).unwrap()).unwrap();
        assert!(suggestions
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["key"] == "sansevieria"));
    }

    #[test]
    fn climate_change_recalculates_plants_over_ffi() {
        let app = WaterMeApp::in_memory().unwrap();
        app.plant_add(NewPlant {
            name: "Monstera".into(),
            species: Some("monstera".into()),
            ..Default::default()
        })
        .unwrap();
        let before: serde_json::Value =
            serde_json::from_str(&app.plant_list(false).unwrap()).unwrap();
        let de_days = before[0]["schedule"]["interval_days"].as_u64().unwrap();

        let config: serde_json::Value =
            serde_json::from_str(&app.configure_climate("AU".into()).unwrap()).unwrap();
        assert_eq!(config["country"], "AU");
        assert!(config["recalculated"].as_u64().unwrap() >= 1);
        let after: serde_json::Value =
            serde_json::from_str(&app.plant_list(false).unwrap()).unwrap();
        let au_days = after[0]["schedule"]["interval_days"].as_u64().unwrap();
        assert_ne!(de_days, au_days, "country change must update stored plans");

        // A second refresh with unchanged country/month is a no-op.
        let again: serde_json::Value =
            serde_json::from_str(&app.refresh_schedules().unwrap()).unwrap();
        assert_eq!(again["recalculated"], 0);
    }

    #[test]
    fn southern_hemisphere_catalog_inverts_season() {
        let app = WaterMeApp::in_memory().unwrap();
        let north: serde_json::Value = serde_json::from_str(
            &app.species_catalog("DE".into(), 1, None, None, None, None)
                .unwrap(),
        )
        .unwrap();
        let south: serde_json::Value = serde_json::from_str(
            &app.species_catalog("AU".into(), 1, None, None, None, None)
                .unwrap(),
        )
        .unwrap();
        assert_ne!(north[0]["season"], south[0]["season"]);
        assert_eq!(north[0]["hemisphere"], "north");
        assert_eq!(south[0]["hemisphere"], "south");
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

    #[test]
    fn catalogue_and_autofill_are_localized() {
        let app = WaterMeApp::in_memory().unwrap();
        let entry = |value: &serde_json::Value, key: &str| {
            value
                .as_array()
                .unwrap()
                .iter()
                .find(|e| e["key"].as_str() == Some(key))
                .unwrap()
                .clone()
        };

        let german: serde_json::Value = serde_json::from_str(
            &app.species_catalog("DE".into(), 12, None, None, None, None)
                .unwrap(),
        )
        .unwrap();
        let de = entry(&german, "sansevieria");
        assert_eq!(de["display_name"], "Bogenhanf");
        assert!(de["care_notes"].as_str().unwrap().contains("Umtopfen"));

        let config: serde_json::Value =
            serde_json::from_str(&app.configure_language("en-US".into()).unwrap()).unwrap();
        assert_eq!(config["language"], "en");

        let english: serde_json::Value = serde_json::from_str(
            &app.species_catalog("DE".into(), 12, None, None, None, None)
                .unwrap(),
        )
        .unwrap();
        let en = entry(&english, "sansevieria");
        assert_eq!(english.as_array().unwrap().len(), 201);
        assert_eq!(en["display_name"], "Snake Plant");
        assert!(en["care_notes"].as_str().unwrap().contains("Repotting"));
        assert!(!en["care_notes"].as_str().unwrap().contains("Umtopfen"));
        // Only text changes; every care value stays identical.
        assert_eq!(de["watering_interval_days"], en["watering_interval_days"]);
        assert_eq!(de["amount_ml"], en["amount_ml"]);
        assert_eq!(
            de["recommended_interval_days"],
            en["recommended_interval_days"]
        );
        assert_eq!(de["water_quality"], en["water_quality"]);
        assert_eq!(de["season"], en["season"]);

        let suggestions: serde_json::Value =
            serde_json::from_str(&app.species_suggest("snake".into()).unwrap()).unwrap();
        assert!(suggestions
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["display_name"] == "Snake Plant"));

        let plant: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "My snake plant".into(),
                species: Some("sansevieria".into()),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(plant["species_display"], "Snake Plant");
        assert!(plant["care_notes"].as_str().unwrap().contains("Repotting"));

        // Errors crossing the FFI boundary are localized too.
        let missing = app
            .plant_show("does-not-exist".into())
            .unwrap_err()
            .to_string();
        assert!(missing.contains("no plant found"), "{missing}");

        // Unknown language codes fall back to German ("it" is UI-only now).
        app.configure_language("el".into()).unwrap();
        let fallback: serde_json::Value = serde_json::from_str(
            &app.species_catalog("DE".into(), 12, None, None, None, None)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(entry(&fallback, "sansevieria")["display_name"], "Bogenhanf");
    }

    #[test]
    fn all_six_languages_are_exposed_over_ffi() {
        let app = WaterMeApp::in_memory().unwrap();
        let entry = |value: &serde_json::Value, key: &str| {
            value
                .as_array()
                .unwrap()
                .iter()
                .find(|e| e["key"].as_str() == Some(key))
                .unwrap()
                .clone()
        };
        let expected = [
            ("de", "Bogenhanf", "Umtopfen"),
            ("en", "Snake Plant", "Repotting"),
            ("fr", "Sansevieria", "Rempotage"),
            ("es", "Lengua de suegra", "Trasplante"),
            ("zh", "虎尾兰", "换盆"),
            ("tl", "Sansevieria", "Paglipat"),
        ];
        for (code, name, repotting) in expected {
            let config: serde_json::Value =
                serde_json::from_str(&app.configure_language(code.into()).unwrap()).unwrap();
            assert_eq!(config["language"], code);
            assert_eq!(config["catalogue_language"], code);
            assert_eq!(config["supported"].as_array().unwrap().len(), 6);
            assert_eq!(config["ui_only"].as_array().unwrap().len(), 16);

            let catalog: serde_json::Value = serde_json::from_str(
                &app.species_catalog("DE".into(), 12, None, None, None, None)
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(catalog.as_array().unwrap().len(), 201);
            let snake = entry(&catalog, "sansevieria");
            assert_eq!(snake["display_name"], name, "language {code}");
            assert!(
                snake["care_notes"].as_str().unwrap().contains(repotting),
                "language {code} lost the repotting hint"
            );
            // Only text is localized; every care value stays identical.
            assert_eq!(snake["watering_interval_days"], 21);
            assert_eq!(snake["amount_ml"], 200);
            assert_eq!(snake["water_quality"], "distilled");
        }

        // Region/script variants and the Filipino alias resolve correctly.
        for (code, expected_code) in [
            ("zh-Hans", "zh"),
            ("zh-TW", "zh"),
            ("fil-PH", "tl"),
            ("tl", "tl"),
            ("es-419", "es"),
            ("fr-CA", "fr"),
        ] {
            let config: serde_json::Value =
                serde_json::from_str(&app.configure_language(code.into()).unwrap()).unwrap();
            assert_eq!(config["language"], expected_code, "code {code}");
        }
    }

    #[test]
    fn ui_only_languages_get_an_english_catalogue() {
        let app = WaterMeApp::in_memory().unwrap();
        let entry = |value: &serde_json::Value, key: &str| {
            value
                .as_array()
                .unwrap()
                .iter()
                .find(|e| e["key"].as_str() == Some(key))
                .unwrap()
                .clone()
        };
        for code in ["it", "nl", "pt", "ru", "ja", "ar", "hi", "vi"] {
            let config: serde_json::Value =
                serde_json::from_str(&app.configure_language(code.into()).unwrap()).unwrap();
            assert_eq!(config["language"], code, "code {code}");
            assert_eq!(config["catalogue_language"], "en", "code {code}");
            assert_eq!(config["ui_only"].as_array().unwrap().len(), 16);

            let catalog: serde_json::Value = serde_json::from_str(
                &app.species_catalog("DE".into(), 12, None, None, None, None)
                    .unwrap(),
            )
            .unwrap();
            let snake = entry(&catalog, "sansevieria");
            assert_eq!(snake["display_name"], "Snake Plant", "code {code}");
            assert!(
                snake["care_notes"].as_str().unwrap().contains("Repotting"),
                "code {code} must use English care prose"
            );
        }

        let br: serde_json::Value =
            serde_json::from_str(&app.configure_language("pt-BR".into()).unwrap()).unwrap();
        assert_eq!(br["language"], "pt-BR");
        assert_eq!(br["catalogue_language"], "en");
    }

    #[test]
    fn initial_watering_event_starts_the_cycle() {
        let app = WaterMeApp::in_memory().unwrap();
        let today = calendar::local_date(chrono::Utc::now());
        let recent = (today - chrono::Duration::days(2))
            .format("%Y-%m-%d")
            .to_string();
        app.plant_add(NewPlant {
            name: "Monstera".into(),
            species: Some("monstera".into()),
            last_watered_at: Some(recent.clone()),
            ..Default::default()
        })
        .unwrap();

        // A recent initial watering means the plant is NOT immediately due.
        let due: serde_json::Value = serde_json::from_str(&app.due().unwrap()).unwrap();
        assert!(
            due.as_array().unwrap().is_empty(),
            "recently watered plant must not be due"
        );

        // The seeded events are append-only history, never a plant mutation.
        // A missing `last_fertilized_at` starts the fertilizing cycle today.
        let history: serde_json::Value =
            serde_json::from_str(&app.history("Monstera".into(), 10).unwrap()).unwrap();
        let events = history.as_array().unwrap();
        let waterings: Vec<_> = events
            .iter()
            .filter(|event| event["fertilized"] == false && event["special_care_task_id"].is_null())
            .collect();
        let fertilizings: Vec<_> = events
            .iter()
            .filter(|event| event["fertilized"] == true)
            .collect();
        assert_eq!(waterings.len(), 1);
        assert_eq!(fertilizings.len(), 1);
        assert!(waterings[0]["occurred_at"]
            .as_str()
            .unwrap()
            .starts_with(&recent));

        // An old initial date makes the plant due right away.
        let old = (today - chrono::Duration::days(60))
            .format("%Y-%m-%d")
            .to_string();
        app.plant_add(NewPlant {
            name: "Ficus".into(),
            species: Some("ficus".into()),
            last_watered_at: Some(old),
            ..Default::default()
        })
        .unwrap();
        let due: serde_json::Value = serde_json::from_str(&app.due().unwrap()).unwrap();
        assert!(
            due.as_array()
                .unwrap()
                .iter()
                .any(|d| d["plant"]["name"] == "Ficus"),
            "old initial watering must make the plant due"
        );

        // Malformed dates fail cleanly and leave no half-created plant.
        let err = app
            .plant_add(NewPlant {
                name: "Bad".into(),
                last_watered_at: Some("not-a-date".into()),
                ..Default::default()
            })
            .unwrap_err();
        assert!(err.to_string().contains("invalid last_watered_at"));
        let plants: serde_json::Value =
            serde_json::from_str(&app.plant_list(false).unwrap()).unwrap();
        assert!(
            !plants
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["name"] == "Bad"),
            "a rejected date must not create a plant"
        );
    }

    #[test]
    fn adding_without_dates_starts_water_and_fertilizer_cycles_today() {
        let app = WaterMeApp::in_memory().unwrap();
        let today = chrono::Utc::now()
            .date_naive()
            .format("%Y-%m-%d")
            .to_string();

        let created: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Neu".into(),
                species: Some("monstera".into()),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        let id = created["id"].as_str().unwrap().to_string();

        // No explicit dates: just watered and just fertilized, nothing overdue.
        let due: serde_json::Value = serde_json::from_str(&app.due().unwrap()).unwrap();
        assert!(due.as_array().unwrap().is_empty());
        let stats: serde_json::Value = serde_json::from_str(&app.stats().unwrap()).unwrap();
        assert_eq!(stats["fertilizer_due"], 0);

        let schedule: serde_json::Value =
            serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        let entry = schedule
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["id"].as_str() == Some(id.as_str()))
            .unwrap();
        assert!(entry["last_watered_at"]
            .as_str()
            .unwrap()
            .starts_with(&today));
        assert!(entry["last_fertilized_at"]
            .as_str()
            .unwrap()
            .starts_with(&today));
        assert_eq!(entry["days_overdue"], 0);
        assert_eq!(entry["fertilizer_due_soon"], false);

        // Species without a fertilizing cycle only seed the watering event.
        let carnivorous: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Fliegenfalle".into(),
                species: Some("venus-flytrap".into()),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        assert!(carnivorous["fertilizer_interval_days"].is_null());
        let cid = carnivorous["id"].as_str().unwrap().to_string();
        let schedule: serde_json::Value =
            serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        let entry = schedule
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["id"].as_str() == Some(cid.as_str()))
            .unwrap();
        assert!(entry["last_watered_at"].as_str().is_some());
        assert!(entry["last_fertilized_at"].is_null());

        // Malformed fertilizing dates are rejected up front as well.
        let err = app
            .plant_add(NewPlant {
                name: "BadFed".into(),
                last_fertilized_at: Some("not-a-date".into()),
                ..Default::default()
            })
            .unwrap_err();
        assert!(err.to_string().contains("invalid last_fertilized_at"));
        let plants: serde_json::Value =
            serde_json::from_str(&app.plant_list(false).unwrap()).unwrap();
        assert!(!plants
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["name"] == "BadFed"));
    }

    #[test]
    fn editing_and_removing_a_plant_work_over_ffi() {
        let app = WaterMeApp::in_memory().unwrap();
        app.plant_add(NewPlant {
            name: "Monstera".into(),
            species: Some("monstera".into()),
            room: Some("Wohnzimmer".into()),
            ..Default::default()
        })
        .unwrap();

        let updated: serde_json::Value = serde_json::from_str(
            &app.plant_update(
                "Monstera".into(),
                PlantChanges { name: Some("Monstera groß".into()), room: Some("Büro".into()), interval_days: Some(10), amount_ml: Some(500), fertilizer_interval_days: Some(0), photo_path: // 0 clears the fertilizing interval
                None, care_notes: Some("Neue Notiz".into()), ..Default::default() },
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(updated["name"], "Monstera groß");
        assert_eq!(updated["room"], "Büro");
        assert_eq!(updated["care_notes"], "Neue Notiz");
        assert_eq!(updated["schedule"]["base_interval_days"], 10);
        assert_eq!(updated["schedule"]["amount_ml"], 500);
        assert!(updated["fertilizer_interval_days"].is_null());

        let focused: serde_json::Value = serde_json::from_str(
            &app.plant_update(
                "Monstera groß".into(),
                PlantChanges {
                    photo_path: Some("/photos/2.jpg".into()),
                    photo_focus_x: Some(0.25),
                    photo_focus_y: Some(1.7),
                    ..Default::default()
                },
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(focused["photo_path"], "/photos/2.jpg");
        assert_eq!(focused["photo_focus_x"], 0.25);
        assert_eq!(focused["photo_focus_y"], 1.0, "focus is clamped to 0..=1");

        // `None` keeps fields untouched.
        let kept: serde_json::Value = serde_json::from_str(
            &app.plant_update(
                "Monstera groß".into(),
                PlantChanges {
                    ..Default::default()
                },
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(kept["name"], "Monstera groß");
        assert_eq!(kept["care_notes"], "Neue Notiz");
        assert_eq!(kept["photo_focus_x"], 0.25);
        assert_eq!(kept["photo_focus_y"], 1.0);

        let cleared: serde_json::Value = serde_json::from_str(
            &app.plant_update(
                "Monstera groß".into(),
                PlantChanges {
                    photo_path: Some(String::new()),
                    ..Default::default()
                },
            )
            .unwrap(),
        )
        .unwrap();
        assert!(
            cleared["photo_path"].is_null(),
            "an empty path removes the photo"
        );

        let removed: serde_json::Value =
            serde_json::from_str(&app.plant_remove("Monstera groß".into()).unwrap()).unwrap();
        assert_eq!(removed["archived"], true);
        let plants: serde_json::Value =
            serde_json::from_str(&app.plant_list(false).unwrap()).unwrap();
        assert!(plants.as_array().unwrap().is_empty());
        // Soft delete: the plant is still present when including archived.
        let all: serde_json::Value = serde_json::from_str(&app.plant_list(true).unwrap()).unwrap();
        assert_eq!(all.as_array().unwrap().len(), 1);
    }

    #[test]
    fn location_and_air_conditioning_are_per_plant() {
        let app = WaterMeApp::in_memory().unwrap();
        app.configure_climate("DE".into()).unwrap();

        let indoor: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Kueche".into(),
                species: Some("monstera".into()),
                room: Some("Kueche".into()),
                location: Some("indoor".into()),
                air_conditioned: Some(true),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(indoor["location"], "indoor");
        assert_eq!(indoor["air_conditioned"], true);

        let balcony: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Balkon".into(),
                species: Some("monstera".into()),
                room: Some("Balkon".into()),
                location: Some("outdoor_year_round".into()),
                air_conditioned: Some(true),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(balcony["location"], "outdoor_year_round");
        // A/C is a room property; outdoors it is dropped.
        assert_eq!(balcony["air_conditioned"], false);

        // The cooled room keeps a longer interval than the sun-exposed balcony.
        let schedule: serde_json::Value =
            serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        let row = |plant: &serde_json::Value| {
            let id = &plant["id"];
            schedule
                .as_array()
                .unwrap()
                .iter()
                .find(|row| &row["id"] == id)
                .cloned()
                .unwrap()
        };
        assert!(
            row(&indoor)["effective_days"].as_u64().unwrap()
                < row(&balcony)["effective_days"].as_u64().unwrap(),
            "outdoor summer heat must shorten the interval"
        );

        // Year-round outdoor in Germany is a frost risk for a monstera.
        let warnings: serde_json::Value =
            serde_json::from_str(&app.plant_warnings().unwrap()).unwrap();
        let list = warnings["warnings"].as_array().unwrap();
        assert_eq!(list.len(), 1, "only the outdoor plant is at risk");
        assert_eq!(list[0]["name"], "Balkon");
        assert_eq!(list[0]["kind"], "frost_risk");

        // Moving it back inside removes the warning and restores the profile.
        let moved: serde_json::Value = serde_json::from_str(
            &app.configure_plant_location("Balkon".into(), "indoor".into(), Some(false))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(moved["plant"]["location"], "indoor");
        assert!(moved["warning"].is_null());
        let warnings: serde_json::Value =
            serde_json::from_str(&app.plant_warnings().unwrap()).unwrap();
        assert!(warnings["warnings"].as_array().unwrap().is_empty());
    }

    #[test]
    fn usda_zone_is_validation_checked_and_persisted() {
        let app = WaterMeApp::in_memory().unwrap();
        app.configure_climate("US".into()).unwrap();
        let stats: serde_json::Value = serde_json::from_str(&app.stats().unwrap()).unwrap();
        assert_eq!(stats["needs_zone"], true, "US asks for a zone");
        assert!(stats["usda_zone"].is_null());

        assert!(
            app.configure_usda_zone(Some(1)).is_err(),
            "zone 1 is not offered"
        );
        let stored: serde_json::Value =
            serde_json::from_str(&app.configure_usda_zone(Some(9)).unwrap()).unwrap();
        assert_eq!(stored["usda_zone"], 9);
        assert_eq!(stored["needs_zone"], true);

        let stats: serde_json::Value = serde_json::from_str(&app.stats().unwrap()).unwrap();
        assert_eq!(stats["usda_zone"], 9);
    }

    #[test]
    fn plant_light_and_winter_heating_change_the_profile() {
        let app = WaterMeApp::in_memory().unwrap();
        app.configure_climate("DE".into()).unwrap();

        // Recommendations follow the planned location, light and heating:
        // January in Germany is winter.
        let catalog_entry = |location: &str, light: &str, heated: bool| -> serde_json::Value {
            let catalog: serde_json::Value = serde_json::from_str(
                &app.species_catalog(
                    "DE".into(),
                    1,
                    Some(location.into()),
                    Some(false),
                    Some(light.into()),
                    Some(heated),
                )
                .unwrap(),
            )
            .unwrap();
            catalog
                .as_array()
                .unwrap()
                .iter()
                .find(|entry| entry["key"] == "monstera")
                .cloned()
                .unwrap()
        };
        let days = |entry: &serde_json::Value| -> u64 {
            entry["recommended_interval_days"].as_u64().unwrap()
        };
        let indoor = catalog_entry("indoor", "indirect", false);
        let heated = catalog_entry("indoor", "indirect", true);
        assert!(
            days(&heated) < days(&indoor),
            "a heated winter room must shorten the interval"
        );
        let sun = catalog_entry("outdoor_year_round", "direct", false);
        let shade = catalog_entry("outdoor_year_round", "low", false);
        assert!(
            days(&shade) > days(&sun),
            "shade keeps the pot wet longer than full sun"
        );

        // Explicit light wins; heating is dropped for year-round outdoor plants.
        let balcony: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Balkon".into(),
                species: Some("monstera".into()),
                location: Some("outdoor_year_round".into()),
                light: Some("direct".into()),
                heated_in_winter: Some(true),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(balcony["light"], "direct");
        assert_eq!(balcony["heated_in_winter"], false);

        let shaded: serde_json::Value = serde_json::from_str(
            &app.configure_plant_light("Balkon".into(), "low".into())
                .unwrap(),
        )
        .unwrap();
        assert_eq!(shaded["light"], "low");
        assert!(
            shaded["schedule"]["interval_days"].as_u64().unwrap()
                > balcony["schedule"]["interval_days"].as_u64().unwrap(),
            "shade stretches the outdoor interval"
        );

        // Without an explicit light the species proposal fills the field.
        let inside: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Zimmer".into(),
                species: Some("sansevieria".into()),
                location: Some("indoor".into()),
                air_conditioned: Some(false),
                heated_in_winter: Some(true),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(inside["light"], "low", "sansevieria is a low-light plant");
        assert_eq!(inside["heated_in_winter"], true);

        let off: serde_json::Value =
            serde_json::from_str(&app.configure_plant_heating("Zimmer".into(), false).unwrap())
                .unwrap();
        assert_eq!(off["heated_in_winter"], false);

        // Seasonal outdoor plants spend the winter indoors, so the heating flag
        // stays; year-round outdoor plants lose it.
        app.configure_plant_heating("Zimmer".into(), true).unwrap();
        let seasonal: serde_json::Value = serde_json::from_str(
            &app.configure_plant_location("Zimmer".into(), "outdoor_seasonal".into(), None)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(seasonal["plant"]["heated_in_winter"], true);
        let yearly: serde_json::Value = serde_json::from_str(
            &app.configure_plant_location("Zimmer".into(), "outdoor_year_round".into(), None)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(yearly["plant"]["heated_in_winter"], false);
    }

    #[test]
    fn initial_fertilization_date_starts_its_own_cycle() {
        let app = WaterMeApp::in_memory().unwrap();
        let today = calendar::local_date(chrono::Utc::now());
        let recent = (today - chrono::Duration::days(1))
            .format("%Y-%m-%d")
            .to_string();
        let old = (today - chrono::Duration::days(60))
            .format("%Y-%m-%d")
            .to_string();

        let a: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Monstera".into(),
                species: Some("monstera".into()),
                last_watered_at: Some(old.clone()),
                last_fertilized_at: Some(recent),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        let _b: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Ficus".into(),
                species: Some("ficus".into()),
                last_watered_at: Some(old.clone()),
                last_fertilized_at: Some(old),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();

        // Only the plant with the old fertilization date is due.
        let stats: serde_json::Value = serde_json::from_str(&app.stats().unwrap()).unwrap();
        assert_eq!(stats["fertilizer_due"], 1);

        // A fertilizing event must not be mistaken for a watering: both plants
        // still show up in the watering list because their last watering is old.
        let due: serde_json::Value = serde_json::from_str(&app.due().unwrap()).unwrap();
        assert_eq!(due.as_array().unwrap().len(), 2);

        // Malformed dates fail cleanly.
        assert!(app
            .plant_seed_fertilization(a["id"].as_str().unwrap().into(), "not-a-date".into(),)
            .unwrap_err()
            .to_string()
            .contains("invalid fertilization date"));
    }

    #[test]
    fn watering_and_fertilizing_by_id_disambiguate_substring_names() {
        let app = WaterMeApp::in_memory().unwrap();
        let jade: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Geldbaum".into(),
                species: Some("jade-plant".into()),
                fertilizer_interval_days: Some(0),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        let velvet: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Samt-Geldbaum".into(),
                species: Some("crassula-swaziensis".into()),
                fertilizer_interval_days: Some(0),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();

        // A bare name that is contained in both names is genuinely ambiguous.
        let err = app
            .water("Geldbaum".into(), None, None)
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("mehrdeutig") || err.contains("ambiguous"),
            "{err}"
        );

        // Actions sent with the plant id hit exactly the intended plant.
        app.water(jade["id"].as_str().unwrap().into(), None, None)
            .unwrap();
        app.fertilize(velvet["id"].as_str().unwrap().into(), None)
            .unwrap();
        app.water(velvet["id"].as_str().unwrap().into(), None, None)
            .unwrap();

        let schedule: serde_json::Value =
            serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        let entries = schedule.as_array().unwrap();
        let jade_entry = entries
            .iter()
            .find(|e| e["id"] == jade["id"])
            .expect("jade in schedule");
        let velvet_entry = entries
            .iter()
            .find(|e| e["id"] == velvet["id"])
            .expect("velvet in schedule");
        // Both plants have a recent watering, but only the velvet plant was
        // fertilized.
        assert!(jade_entry["last_watered_at"].as_str().is_some());
        assert!(velvet_entry["last_watered_at"].as_str().is_some());
        assert!(velvet_entry["last_fertilized_at"].as_str().is_some());
        assert!(jade_entry["last_fertilized_at"].is_null());
    }

    #[test]
    fn plant_schedule_exposes_due_dates_for_all_plants() {
        let app = WaterMeApp::in_memory().unwrap();
        app.plant_add(NewPlant {
            name: "Monstera".into(),
            species: Some("monstera".into()),
            ..Default::default()
        })
        .unwrap();
        app.plant_add(NewPlant {
            name: "Bogenhanf".into(),
            species: Some("sansevieria".into()),
            ..Default::default()
        })
        .unwrap();
        let list: serde_json::Value = serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        let entries = list.as_array().unwrap();
        assert_eq!(entries.len(), 2);
        for entry in entries {
            assert!(!entry["id"].as_str().unwrap().is_empty());
            assert!(entry["due_at"].as_str().is_some());
            assert!(entry["days_overdue"].as_i64().is_some());
            assert!(entry["last_watered_at"].is_null() || entry["last_watered_at"].is_string());
            assert!(
                entry["last_fertilized_at"].is_null() || entry["last_fertilized_at"].is_string()
            );
            assert!(entry["fertilizer_due_soon"].is_boolean());
        }
    }

    #[test]
    fn fertilize_action_appears_only_close_to_due_date() {
        let app = WaterMeApp::in_memory().unwrap();
        let today = calendar::local_date(chrono::Utc::now());
        let almost_due = (today - chrono::Duration::days(12))
            .format("%Y-%m-%d")
            .to_string();

        fn add(
            app: &WaterMeApp,
            name: &str,
            species: &str,
            last_fertilized_at: Option<String>,
        ) -> String {
            let value: serde_json::Value = serde_json::from_str(
                &app.plant_add(NewPlant {
                    name: name.into(),
                    species: Some(species.into()),
                    last_fertilized_at,
                    ..Default::default()
                })
                .unwrap(),
            )
            .unwrap();
            value["id"].as_str().unwrap().to_string()
        }

        // Monstera: 14-day fertilizing interval.
        // Missing date -> just fertilized, so the action stays hidden.
        let fresh = add(&app, "Fresh", "monstera", None);
        let soon = add(&app, "Soon", "monstera", Some(almost_due));
        // Carnivorous species have no fertilizing interval at all.
        let none = add(&app, "None", "venus-flytrap", None);

        let list: serde_json::Value = serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        let find = |id: &str| {
            list.as_array()
                .unwrap()
                .iter()
                .find(|e| e["id"].as_str() == Some(id))
                .unwrap()
                .clone()
        };
        assert_eq!(find(&fresh)["fertilizer_due_soon"], false);
        assert_eq!(find(&soon)["fertilizer_due_soon"], true);
        assert_eq!(find(&none)["fertilizer_due_soon"], false);
    }

    #[test]
    fn snoozing_postpones_the_due_date_without_watering() {
        let app = WaterMeApp::in_memory().unwrap();
        let today = calendar::local_date(chrono::Utc::now());
        let old = (today - chrono::Duration::days(60))
            .format("%Y-%m-%d")
            .to_string();
        let created: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Farn".into(),
                species: Some("monstera".into()),
                last_watered_at: Some(old),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        let id = created["id"].as_str().unwrap().to_string();

        let due: serde_json::Value = serde_json::from_str(&app.due().unwrap()).unwrap();
        assert_eq!(due.as_array().unwrap().len(), 1);
        let before: serde_json::Value =
            serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        let watered_before = before.as_array().unwrap()[0]["last_watered_at"].clone();

        // Snooze 4 days: gone from the due list, schedule reports the new date.
        app.plant_snooze(id.clone(), 4).unwrap();
        let due: serde_json::Value = serde_json::from_str(&app.due().unwrap()).unwrap();
        assert!(due.as_array().unwrap().is_empty());
        let list: serde_json::Value = serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        let find = |list: &serde_json::Value, id: &str| {
            list.as_array()
                .unwrap()
                .iter()
                .find(|e| e["id"].as_str() == Some(id))
                .unwrap()
                .clone()
        };
        assert_eq!(
            find(&list, &id)["snoozed_until"].as_str().unwrap(),
            (today + chrono::Duration::days(4)).to_string()
        );
        assert_eq!(find(&list, &id)["days_overdue"], 0);
        // Snoozing records no watering: the last real date stays untouched.
        assert_eq!(find(&list, &id)["last_watered_at"], watered_before);

        // The UI window is 1-10 days.
        assert!(app.plant_snooze(id.clone(), 0).is_err());
        assert!(app.plant_snooze(id.clone(), 11).is_err());

        // Actually watering clears the snooze again.
        app.water(id.clone(), None, None).unwrap();
        let list: serde_json::Value = serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        assert_eq!(find(&list, &id)["snoozed_until"], serde_json::Value::Null);
        assert!(find(&list, &id)["last_watered_at"].is_string());
    }

    #[test]
    fn interval_trend_offers_and_applies_an_adjustment() {
        let app = WaterMeApp::in_memory().unwrap();
        let created: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Trendy".into(),
                species: Some("monstera".into()),
                interval_days: Some(7),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        let id = created["id"].as_str().unwrap().to_string();
        let planned = created["schedule"]["interval_days"].as_u64().unwrap() as i64;
        // Three gaps, each three days later than the planned cycle.
        let today = calendar::local_date(chrono::Utc::now());
        for step in (0..4).rev() {
            let date = (today - chrono::Duration::days(step * (planned + 3)))
                .format("%Y-%m-%d")
                .to_string();
            app.plant_record_watering_at(id.clone(), date).unwrap();
        }

        let trends: serde_json::Value = serde_json::from_str(&app.plant_trends().unwrap()).unwrap();
        let trends = trends.as_array().unwrap();
        assert_eq!(trends.len(), 1, "one proposal for the drifting plant");
        let proposal = &trends[0];
        assert_eq!(proposal["name"], "Trendy");
        assert_eq!(proposal["direction"], "later");
        assert_eq!(proposal["consecutive"], 3);
        assert_eq!(proposal["rounded_deviation"], 3);
        // The dialog shows the rhythm actually kept vs. the effective cycle...
        assert_eq!(proposal["average_gap_days"], planned + 3);
        assert_eq!(proposal["current_effective_days"], planned);
        assert!(proposal["new_effective_days"].as_u64().unwrap() > planned as u64);
        // ...while the stored base interval moves proportionally (the season
        // scales it, so 3 days on a 15-day December cycle is not 3 days base).
        let expected_base = (7.0 * (planned + 3) as f64 / planned as f64).round() as u64;
        assert_eq!(proposal["current_base_days"], 7);
        assert_eq!(proposal["suggested_base_days"], expected_base);

        // Declining suppresses exactly this value.
        app.plant_dismiss_trend(id.clone()).unwrap();
        let trends: serde_json::Value = serde_json::from_str(&app.plant_trends().unwrap()).unwrap();
        assert!(trends.as_array().unwrap().is_empty());

        // Accepting applies the recomputed suggestion to the base interval.
        let applied: serde_json::Value =
            serde_json::from_str(&app.plant_apply_trend(id.clone()).unwrap()).unwrap();
        assert_eq!(applied["schedule"]["base_interval_days"], expected_base);
        assert_eq!(applied["trend_dismissed_days"], serde_json::Value::Null);
        // The old waterings are now baked into the interval: no immediate
        // counter-suggestion from the same history.
        assert!(applied["trend_baseline_at"].is_string());
        let trends: serde_json::Value = serde_json::from_str(&app.plant_trends().unwrap()).unwrap();
        assert!(
            trends.as_array().unwrap().is_empty(),
            "the adjusted history must not ask again: {trends}"
        );

        // A plant without a history has no proposal.
        let fresh: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Frisch".into(),
                species: Some("monstera".into()),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        let fresh_id = fresh["id"].as_str().unwrap().to_string();
        let trends: serde_json::Value = serde_json::from_str(&app.plant_trends().unwrap()).unwrap();
        assert!(trends
            .as_array()
            .unwrap()
            .iter()
            .all(|entry| entry["id"] != fresh_id.as_str()));
    }

    #[test]
    fn correcting_last_dates_adapts_the_current_cycle() {
        let app = WaterMeApp::in_memory().unwrap();
        let today_date = calendar::local_date(chrono::Utc::now());
        let today = today_date.format("%Y-%m-%d").to_string();
        let past = (today_date - chrono::Duration::days(60))
            .format("%Y-%m-%d")
            .to_string();
        let created: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Monstera".into(),
                species: Some("monstera".into()),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        let id = created["id"].as_str().unwrap().to_string();

        // Missing dates start both cycles today: nothing is overdue yet.
        let before: serde_json::Value = serde_json::from_str(&app.due().unwrap()).unwrap();
        assert!(before.as_array().unwrap().is_empty());
        let stats: serde_json::Value = serde_json::from_str(&app.stats().unwrap()).unwrap();
        assert_eq!(stats["fertilizer_due"], 0);
        let list: serde_json::Value = serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        let entry = &list.as_array().unwrap()[0];
        assert!(entry["last_watered_at"]
            .as_str()
            .unwrap()
            .starts_with(&today));
        assert!(entry["last_fertilized_at"]
            .as_str()
            .unwrap()
            .starts_with(&today));
        assert_eq!(entry["days_overdue"], 0);
        assert_eq!(entry["fertilizer_due_soon"], false);

        // Backdating "last watered" must override the seeded "today" event.
        app.plant_record_watering_at(id.clone(), past.clone())
            .unwrap();
        let after: serde_json::Value = serde_json::from_str(&app.due().unwrap()).unwrap();
        assert_eq!(after.as_array().unwrap().len(), 1);
        let list: serde_json::Value = serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        assert!(list.as_array().unwrap()[0]["last_watered_at"]
            .as_str()
            .unwrap()
            .starts_with(&past));

        // The same correction works for the fertilizing cycle.
        app.plant_seed_fertilization(id.clone(), past.clone())
            .unwrap();
        let stats: serde_json::Value = serde_json::from_str(&app.stats().unwrap()).unwrap();
        assert_eq!(stats["fertilizer_due"], 1);
        let list: serde_json::Value = serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        assert!(list.as_array().unwrap()[0]["last_fertilized_at"]
            .as_str()
            .unwrap()
            .starts_with(&past));

        // Correcting "last watered" back to today clears the due state.
        app.plant_record_watering_at(id.clone(), today).unwrap();
        let due: serde_json::Value = serde_json::from_str(&app.due().unwrap()).unwrap();
        assert!(due.as_array().unwrap().is_empty());

        // Bad dates fail cleanly.
        assert!(app
            .plant_record_watering_at(id, "not-a-date".into())
            .unwrap_err()
            .to_string()
            .contains("invalid watering date"));
    }

    #[test]
    fn care_pause_pauses_due_and_bundles_on_return_day() {
        let app = WaterMeApp::in_memory().unwrap();
        let created: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Monstera".into(),
                species: None,
                room: Some("Wohnzimmer".into()),
                interval_days: Some(7),
                amount_ml: Some(300),
                care_notes: None,
                fertilizer_interval_days: Some(14),
                photo_path: None,
                photo_focus_x: None,
                photo_focus_y: None,
                last_watered_at: Some("2026-01-01".into()),
                last_fertilized_at: Some("2026-01-01".into()),
                location: None,
                light: None,
                air_conditioned: None,
                heated_in_winter: None,
                pot_size_cm: None,
                pot_height_cm: None,
                pot_material: None,
                drainage: None,
                substrate: None,
                location_detail: None,
                barcode: None,
                price: None,
                acquired_on: None,
                tags: None,
                notes: None,
            })
            .unwrap(),
        )
        .unwrap();
        assert!(!created["id"].as_str().unwrap().is_empty());

        // Bad / past dates are rejected.
        assert!(app.configure_care_pause(Some("nope".into())).is_err());
        assert!(app.configure_care_pause(Some("2020-01-01".into())).is_err());

        let until =
            (calendar::local_date(chrono::Utc::now()) + chrono::Duration::days(5)).to_string();
        let result: serde_json::Value =
            serde_json::from_str(&app.configure_care_pause(Some(until.clone())).unwrap()).unwrap();
        assert_eq!(result["care_pause_until"], until);
        assert_eq!(result["active"], true);

        let stats: serde_json::Value = serde_json::from_str(&app.stats().unwrap()).unwrap();
        assert_eq!(stats["due"], 0);
        assert_eq!(stats["fertilizer_due"], 0);
        assert_eq!(stats["care_pause_until"], until);

        let due: serde_json::Value = serde_json::from_str(&app.due().unwrap()).unwrap();
        assert!(due.as_array().unwrap().is_empty());

        // plant_schedule clamps due dates to the return day and hides the
        // fertilize button while paused.
        let schedule: serde_json::Value =
            serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        let entry = &schedule.as_array().unwrap()[0];
        for field in ["due_at", "fertilizer_due_at"] {
            let at = chrono::DateTime::parse_from_rfc3339(entry[field].as_str().unwrap()).unwrap();
            let day = calendar::local_date(at.with_timezone(&chrono::Utc));
            assert_eq!(day.to_string(), until, "{field}");
        }
        assert_eq!(entry["days_overdue"], 0);
        assert_eq!(entry["fertilizer_due_soon"], false);

        // Ending the pause clears it and brings the overdue plant back.
        let ended: serde_json::Value =
            serde_json::from_str(&app.configure_care_pause(None).unwrap()).unwrap();
        assert!(ended["care_pause_until"].is_null());
        assert_eq!(ended["active"], false);
        let stats: serde_json::Value = serde_json::from_str(&app.stats().unwrap()).unwrap();
        assert_eq!(stats["due"], 1);
    }

    #[test]
    fn special_care_is_localized_and_round_trips_over_ffi() {
        let app = WaterMeApp::in_memory().unwrap();
        app.configure_language("de".into()).unwrap();
        let today = chrono::Utc::now()
            .date_naive()
            .format("%Y-%m-%d")
            .to_string();
        let created: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Monstera".into(),
                species: Some("monstera".into()),
                room: Some("Wohnzimmer".into()),
                fertilizer_interval_days: Some(14),
                last_watered_at: Some(today.clone()),
                last_fertilized_at: Some(today.clone()),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        let id = created["id"].as_str().unwrap().to_string();
        let seeded_tasks = created["special_care_tasks"].as_array().unwrap().len();
        assert!(seeded_tasks >= 2);

        // Seeded tasks start their cycle at the initial date: nothing due now.
        let due: serde_json::Value =
            serde_json::from_str(&app.special_care_due().unwrap()).unwrap();
        assert!(due.as_array().unwrap().is_empty());
        let schedule: serde_json::Value =
            serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        let entry = &schedule.as_array().unwrap()[0];
        assert_eq!(entry["special_care_enabled"], true);
        assert_eq!(entry["special_care_due_count"], 0);
        let schedule_tasks = entry["special_care_tasks"].as_array().unwrap();
        assert!(schedule_tasks
            .iter()
            .any(|task| task["kind"] == "fertilize"));
        let names: Vec<&str> = schedule_tasks
            .iter()
            .filter_map(|task| task["name"].as_str())
            .collect();
        assert!(
            names.contains(&"Blätter abwischen"),
            "localized German titles: {names:?}"
        );

        // Kinds come localized as well.
        let kinds: serde_json::Value =
            serde_json::from_str(&app.special_care_kinds().unwrap()).unwrap();
        let kinds = kinds.as_array().unwrap();
        assert!(kinds
            .iter()
            .any(|kind| kind["kind"] == "custom" && kind["name"] == "Eigene Aufgabe"));
        assert!(kinds.iter().any(|kind| kind["kind"] == "pest_control"));
        assert!(kinds.iter().any(|kind| {
            kind["kind"] == "repotting"
                && kind["name"] == "Umtopfen"
                && kind["default_interval_days"] == 730
        }));

        // Add a custom task: due immediately, visible in due/schedule/stats.
        let added: serde_json::Value = serde_json::from_str(
            &app.special_care_add_task(
                id.clone(),
                "Staub wischen".into(),
                "custom".into(),
                1,
                "Regal abwischen".into(),
            )
            .unwrap(),
        )
        .unwrap();
        let custom = added["special_care_tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|task| task["name"] == "Staub wischen")
            .unwrap()
            .clone();
        let custom_id = custom["id"].as_str().unwrap().to_string();
        let due: serde_json::Value =
            serde_json::from_str(&app.special_care_due().unwrap()).unwrap();
        let custom_due = due
            .as_array()
            .unwrap()
            .iter()
            .find(|task| task["task_id"] == custom_id.as_str())
            .unwrap();
        assert_eq!(custom_due["name"], "Staub wischen");
        assert_eq!(custom_due["instructions"], "Regal abwischen");
        assert_eq!(custom_due["is_custom"], true);
        assert_eq!(custom_due["plant_name"], "Monstera");
        let schedule: serde_json::Value =
            serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        assert_eq!(schedule.as_array().unwrap()[0]["special_care_due_count"], 1);
        let stats: serde_json::Value = serde_json::from_str(&app.stats().unwrap()).unwrap();
        assert_eq!(stats["special_care_enabled"], true);
        assert_eq!(stats["special_care_due"], 1);

        // Task management returns stored name/instructions for editing.
        let tasks: serde_json::Value =
            serde_json::from_str(&app.special_care_tasks(id.clone()).unwrap()).unwrap();
        assert_eq!(tasks["special_care_enabled"], true);
        let task_entry = tasks["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|task| task["task_id"] == custom_id.as_str())
            .unwrap();
        assert_eq!(task_entry["stored_name"], "Staub wischen");
        assert_eq!(task_entry["stored_instructions"], "Regal abwischen");
        assert_eq!(task_entry["due"], true);

        // Complete -> append-only event, not watering, due list clears.
        let completed: serde_json::Value = serde_json::from_str(
            &app.special_care_complete(id.clone(), custom_id.clone(), Some("erledigt".into()))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(completed["special_care_task_id"], custom_id.as_str());
        assert_eq!(completed["special_care_kind"], "custom");
        assert_eq!(completed["fertilized"], false);
        let due: serde_json::Value =
            serde_json::from_str(&app.special_care_due().unwrap()).unwrap();
        assert!(due.as_array().unwrap().is_empty());
        let schedule: serde_json::Value =
            serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        assert_eq!(schedule.as_array().unwrap()[0]["special_care_due_count"], 0);
        // Watering cycle stayed where it was (today's seed).
        assert!(schedule.as_array().unwrap()[0]["last_watered_at"]
            .as_str()
            .unwrap()
            .starts_with(&today));

        // Snooze a due task by 3 days, then complete clears it.
        let added: serde_json::Value = serde_json::from_str(
            &app.special_care_add_task(id.clone(), "".into(), "misting".into(), 1, "".into())
                .unwrap(),
        )
        .unwrap();
        let mist = added["special_care_tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|task| {
                task["kind"] == "misting" && task["id"].as_str() != Some("default:misting")
            })
            .unwrap()
            .clone();
        let mist_id = mist["id"].as_str().unwrap().to_string();
        let due: serde_json::Value =
            serde_json::from_str(&app.special_care_due().unwrap()).unwrap();
        assert!(due
            .as_array()
            .unwrap()
            .iter()
            .any(|task| task["task_id"] == mist_id.as_str()));
        app.special_care_snooze(id.clone(), mist_id.clone(), 3)
            .unwrap();
        let due: serde_json::Value =
            serde_json::from_str(&app.special_care_due().unwrap()).unwrap();
        assert!(due
            .as_array()
            .unwrap()
            .iter()
            .all(|task| task["task_id"] != mist_id.as_str()));
        app.special_care_complete(id.clone(), mist_id.clone(), None)
            .unwrap();
        let tasks: serde_json::Value =
            serde_json::from_str(&app.special_care_tasks(id.clone()).unwrap()).unwrap();
        let mist_entry = tasks["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|task| task["task_id"] == mist_id.as_str())
            .unwrap();
        assert!(mist_entry["snoozed_until"].is_null());

        // Update/remove custom task over FFI.
        let updated: serde_json::Value = serde_json::from_str(
            &app.special_care_update_task(
                id.clone(),
                custom_id.clone(),
                "Staub putzen".into(),
                5,
                "Mit Tuch".into(),
                false,
            )
            .unwrap(),
        )
        .unwrap();
        let custom = updated["special_care_tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|task| task["id"] == custom_id.as_str())
            .unwrap();
        assert_eq!(custom["name"], "Staub putzen");
        assert_eq!(custom["enabled"], false);
        assert_eq!(custom["interval_days"], 5);
        app.special_care_remove_task(id.clone(), custom_id.clone())
            .unwrap();

        // Watering-only switch: Special Care disappears, data stays.
        let off: serde_json::Value =
            serde_json::from_str(&app.configure_special_care(false).unwrap()).unwrap();
        assert_eq!(off["special_care_enabled"], false);
        assert_eq!(off["due"], 0);
        let due: serde_json::Value =
            serde_json::from_str(&app.special_care_due().unwrap()).unwrap();
        assert!(due.as_array().unwrap().is_empty());
        let stats: serde_json::Value = serde_json::from_str(&app.stats().unwrap()).unwrap();
        assert_eq!(stats["special_care_enabled"], false);
        assert_eq!(stats["special_care_due"], 0);
        assert_eq!(stats["fertilizer_due"], 0);
        let schedule: serde_json::Value =
            serde_json::from_str(&app.plant_schedule().unwrap()).unwrap();
        let entry = &schedule.as_array().unwrap()[0];
        assert_eq!(entry["special_care_due_count"], 0);
        assert!(entry["special_care_tasks"].as_array().unwrap().is_empty());
        let tasks: serde_json::Value =
            serde_json::from_str(&app.special_care_tasks(id.clone()).unwrap()).unwrap();
        assert_eq!(tasks["special_care_enabled"], false);
        assert!(tasks["tasks"].as_array().unwrap().len() >= 2);

        // Re-enable -> tasks return; localized texts follow the language.
        app.configure_special_care(true).unwrap();
        let tasks: serde_json::Value =
            serde_json::from_str(&app.special_care_tasks(id.clone()).unwrap()).unwrap();
        assert_eq!(tasks["special_care_enabled"], true);
        assert!(tasks["tasks"].as_array().unwrap().len() >= 2);
        app.configure_language("fr".into()).unwrap();
        let kinds: serde_json::Value =
            serde_json::from_str(&app.special_care_kinds().unwrap()).unwrap();
        assert!(kinds
            .as_array()
            .unwrap()
            .iter()
            .any(|kind| kind["kind"] == "custom" && kind["name"] == "Tâche personnalisée"));
        app.configure_language("it".into()).unwrap();
        let kinds: serde_json::Value =
            serde_json::from_str(&app.special_care_kinds().unwrap()).unwrap();
        assert!(kinds
            .as_array()
            .unwrap()
            .iter()
            .any(|kind| kind["kind"] == "custom" && kind["name"] == "Custom task"));
    }

    #[test]
    fn symptom_guide_is_localized_over_ffi() {
        let app = WaterMeApp::in_memory().unwrap();
        let german: serde_json::Value =
            serde_json::from_str(&app.symptom_guide().unwrap()).unwrap();
        let entries = german["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 16);
        assert_eq!(entries[0]["id"], "yellow_leaves");
        assert!(entries[0]["title"].as_str().unwrap().contains("Gelbe"));
        assert!(!german["disclaimer"].as_str().unwrap().is_empty());

        app.configure_language("en".into()).unwrap();
        let english: serde_json::Value =
            serde_json::from_str(&app.symptom_guide().unwrap()).unwrap();
        assert_eq!(english["entries"][0]["title"], "Yellow leaves");
        assert_ne!(
            german["entries"][0]["title"],
            english["entries"][0]["title"]
        );

        app.configure_language("fr".into()).unwrap();
        let french: serde_json::Value =
            serde_json::from_str(&app.symptom_guide().unwrap()).unwrap();
        assert_eq!(french["entries"][0]["title"], "Feuilles jaunes");

        app.configure_language("it".into()).unwrap();
        let italian: serde_json::Value =
            serde_json::from_str(&app.symptom_guide().unwrap()).unwrap();
        assert_eq!(italian, english, "UI-only languages use the English guide");
    }

    #[test]
    fn plant_diary_lists_events_photos_and_enforces_limit() {
        let app = WaterMeApp::in_memory().unwrap();
        let created: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Ficus".into(),
                species: Some("monstera".into()),
                photo_path: Some("/photos/profile.jpg".into()),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        let id = created["id"].as_str().unwrap().to_string();

        // Off by default, then enabled via the device-local switch.
        let stats: serde_json::Value = serde_json::from_str(&app.stats().unwrap()).unwrap();
        assert_eq!(stats["diary_enabled"], false);
        let configured: serde_json::Value =
            serde_json::from_str(&app.configure_diary(true).unwrap()).unwrap();
        assert_eq!(configured["diary_enabled"], true);

        let diary: serde_json::Value =
            serde_json::from_str(&app.plant_diary(id.clone()).unwrap()).unwrap();
        assert_eq!(diary["enabled"], true);
        assert_eq!(diary["photo_limit"], 10);
        assert_eq!(diary["can_add_photo"], true);
        assert_eq!(diary["photos"][0]["id"], "profile");
        assert_eq!(diary["photos"][0]["is_profile"], true);
        assert_eq!(diary["photos"][0]["path"], "/photos/profile.jpg");
        // Adding a plant seeds watering/fertilizing/special-care baselines for
        // the scheduling math; none of them are real diary events.
        assert!(diary["entries"].as_array().unwrap().is_empty());

        // Real care actions show up in the timeline with localized text.
        app.water(id.clone(), None, None).unwrap();
        app.fertilize(id.clone(), None).unwrap();
        let task_id = created["special_care_tasks"][0]["id"]
            .as_str()
            .unwrap()
            .to_string();
        app.special_care_complete(id.clone(), task_id, None)
            .unwrap();
        let diary: serde_json::Value =
            serde_json::from_str(&app.plant_diary(id.clone()).unwrap()).unwrap();
        let entries = diary["entries"].as_array().unwrap();
        assert!(entries.iter().any(|entry| entry["kind"] == "watering"));
        assert!(
            entries
                .iter()
                .filter(|entry| entry["kind"] == "special_care")
                .count()
                >= 2
        );
        assert!(entries
            .iter()
            .all(|entry| !entry["text"].as_str().unwrap().trim().is_empty()));

        // Adding photos puts them in the gallery and in the timeline.
        for index in 0..9 {
            let updated: serde_json::Value = serde_json::from_str(
                &app.plant_diary_add_photo(id.clone(), format!("/photos/d{index}.jpg"))
                    .unwrap(),
            )
            .unwrap();
            assert!(updated["diary_photos"].as_array().unwrap().len() == index + 1);
        }
        let full: serde_json::Value =
            serde_json::from_str(&app.plant_diary(id.clone()).unwrap()).unwrap();
        assert_eq!(full["photos"].as_array().unwrap().len(), 10);
        assert_eq!(full["can_add_photo"], false);
        assert!(full["entries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["kind"] == "photo"));
        assert!(app
            .plant_diary_add_photo(id.clone(), "/photos/overflow.jpg".into())
            .is_err());

        // Promote a diary photo: profile changes, old profile stays in diary.
        let target_id = full["photos"][1]["id"].as_str().unwrap().to_string();
        let promoted: serde_json::Value = serde_json::from_str(
            &app.plant_diary_set_profile_photo(id.clone(), target_id.clone())
                .unwrap(),
        )
        .unwrap();
        assert_eq!(promoted["photo_path"], "/photos/d0.jpg");
        let after_promote: serde_json::Value =
            serde_json::from_str(&app.plant_diary(id.clone()).unwrap()).unwrap();
        assert_eq!(after_promote["photos"][0]["id"], "profile");
        assert_eq!(after_promote["photos"][0]["path"], "/photos/d0.jpg");
        assert_eq!(after_promote["photos"][0]["is_profile"], true);
        assert!(after_promote["photos"]
            .as_array()
            .unwrap()
            .iter()
            .any(|photo| photo["path"] == "/photos/profile.jpg"));
        assert_eq!(after_promote["photos"].as_array().unwrap().len(), 10);

        // Removing the current profile photo removes it completely.
        let removed_profile: serde_json::Value = serde_json::from_str(
            &app.plant_diary_remove_photo(id.clone(), "profile".into())
                .unwrap(),
        )
        .unwrap();
        assert!(removed_profile["photo_path"].is_null());
        let after_remove: serde_json::Value =
            serde_json::from_str(&app.plant_diary(id.clone()).unwrap()).unwrap();
        assert!(after_remove["photos"]
            .as_array()
            .unwrap()
            .iter()
            .all(|photo| !photo["id"].as_str().unwrap().is_empty()));

        // Language switch localizes the timeline text.
        app.configure_language("en".into()).unwrap();
        let english: serde_json::Value =
            serde_json::from_str(&app.plant_diary(id).unwrap()).unwrap();
        assert!(english["entries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["text"].as_str().unwrap().contains("water")));
    }

    #[test]
    fn pot_data_and_watering_advice_round_trip_over_ffi() {
        let app = WaterMeApp::in_memory().unwrap();
        let created: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Monstera".into(),
                species: Some("monstera".into()),
                pot_size_cm: Some(14),
                pot_height_cm: Some(13),
                pot_material: Some("terracotta".into()),
                drainage: Some(true),
                substrate: Some("mineral".into()),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        let id = created["id"].as_str().unwrap().to_string();
        assert_eq!(created["pot_size_cm"], 14);
        assert_eq!(created["pot_height_cm"], 13);
        assert_eq!(created["pot_material"], "terracotta");
        assert_eq!(created["drainage"], true);
        assert_eq!(created["substrate"], "mineral");
        let advice = &created["watering_advice"];
        assert_eq!(advice["recommended_ml"], 400);
        assert_eq!(advice["uses_pot_size"], true);
        assert_eq!(advice["method"], "thorough");
        assert_eq!(advice["risk"], "low");
        assert!(!advice["method_text"].as_str().unwrap().is_empty());
        assert!(!advice["hints"].as_array().unwrap().is_empty());

        // Old plants without pot details still receive a fallback advice.
        let plain: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Ficus".into(),
                species: Some("ficus".into()),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        assert!(plain["pot_size_cm"].is_null());
        assert_eq!(plain["watering_advice"]["recommended_ml"], 350);
        assert_eq!(plain["watering_advice"]["uses_pot_size"], false);

        // Live draft endpoint returns the localized recommendation directly.
        let draft: serde_json::Value = serde_json::from_str(
            &app.watering_advice(WateringDraft {
                species: Some("monstera".into()),
                amount_ml: 0,
                pot_diameter_cm: Some(18),
                pot_height_cm: Some(16),
                pot_material: Some("plastic".into()),
                drainage: Some(false),
                substrate: Some("peat_based".into()),
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(draft["risk"], "high");
        assert_eq!(draft["method"], "careful");
        assert!(draft["recommended_ml"].as_u64().unwrap() > 400);

        // Updating pot fields persists and clearing uses 0 / empty strings.
        let updated: serde_json::Value = serde_json::from_str(
            &app.plant_update(
                id.clone(),
                PlantChanges {
                    pot_size_cm: Some(0),
                    pot_height_cm: Some(0),
                    pot_material: Some(String::new()),
                    drainage: Some(false),
                    substrate: Some("cactus".into()),
                    ..Default::default()
                },
            )
            .unwrap(),
        )
        .unwrap();
        assert!(updated["pot_size_cm"].is_null());
        assert!(updated["pot_height_cm"].is_null());
        assert!(updated["pot_material"].is_null());
        assert_eq!(updated["drainage"], false);
        assert_eq!(updated["substrate"], "cactus");
        let listed: serde_json::Value =
            serde_json::from_str(&app.plant_list(false).unwrap()).unwrap();
        let entry = listed
            .as_array()
            .unwrap()
            .iter()
            .find(|plant| plant["id"] == id.as_str())
            .unwrap();
        assert_eq!(entry["watering_advice"]["uses_pot_size"], false);
        assert_eq!(entry["watering_advice"]["risk"], "high");
    }

    #[test]
    fn extra_fields_toggle_stats_and_csv_round_trip() {
        let app = WaterMeApp::in_memory().unwrap();
        let stats: serde_json::Value = serde_json::from_str(&app.stats().unwrap()).unwrap();
        assert_eq!(stats["extra_fields_enabled"], false);
        let configured: serde_json::Value =
            serde_json::from_str(&app.configure_extra_fields(true).unwrap()).unwrap();
        assert_eq!(configured["extra_fields_enabled"], true);
        let stats: serde_json::Value = serde_json::from_str(&app.stats().unwrap()).unwrap();
        assert_eq!(stats["extra_fields_enabled"], true);

        let created: serde_json::Value = serde_json::from_str(
            &app.plant_add(NewPlant {
                name: "Monstera".into(),
                species: Some("monstera".into()),
                room: Some("Wohnzimmer".into()),
                location_detail: Some("Regal am Ostfenster".into()),
                barcode: Some("WM-12345678".into()),
                price: Some(12.5),
                acquired_on: Some("2024-05-01".into()),
                tags: Some("Blattpflanze, Geschenk; blattpflanze".into()),
                notes: Some("Nicht zu nass".into()),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap();
        let id = created["id"].as_str().unwrap().to_string();
        assert_eq!(created["location_detail"], "Regal am Ostfenster");
        assert_eq!(created["barcode"], "WM-12345678");
        assert_eq!(created["price"], 12.5);
        assert_eq!(created["acquired_on"], "2024-05-01");
        assert_eq!(
            created["tags"],
            serde_json::json!(["Blattpflanze", "Geschenk"])
        );
        assert_eq!(created["notes"], "Nicht zu nass");

        // Backup/sync carries the extended fields without a schema bump.
        let bundle = app.backup_export().unwrap();
        let imported = WaterMeApp::in_memory().unwrap();
        imported.backup_import(bundle).unwrap();
        let restored: serde_json::Value =
            serde_json::from_str(&imported.plant_show(id.clone()).unwrap()).unwrap();
        assert_eq!(restored["location_detail"], "Regal am Ostfenster");
        assert_eq!(restored["barcode"], "WM-12345678");
        assert_eq!(restored["price"], 12.5);
        assert_eq!(
            restored["tags"],
            serde_json::json!(["Blattpflanze", "Geschenk"])
        );

        let collection: serde_json::Value =
            serde_json::from_str(&app.collection_stats().unwrap()).unwrap();
        assert_eq!(collection["plants"], 1);
        assert_eq!(collection["priced_count"], 1);
        assert_eq!(collection["total_price"], 12.5);
        assert_eq!(collection["barcodes"], 1);
        assert_eq!(collection["with_location_detail"], 1);
        assert_eq!(collection["rooms"][0]["name"], "Wohnzimmer");
        assert_eq!(collection["next_watering"].as_array().unwrap().len(), 1);

        let csv = app.export_plants_csv().unwrap();
        assert!(csv.starts_with('\u{feff}'));
        assert!(csv.contains("Monstera"));
        assert!(csv.contains("Regal am Ostfenster"));
        assert!(csv.contains("WM-12345678"));
        assert!(csv.contains("12,50"));
        assert!(csv.contains("Blattpflanze, Geschenk"));

        // Update persists and clearing uses empty strings / 0.0; clearing the
        // tags removes all entries and invalid dates are rejected.
        let updated: serde_json::Value = serde_json::from_str(
            &app.plant_update(
                id.clone(),
                PlantChanges {
                    location_detail: Some(String::new()),
                    barcode: Some(String::new()),
                    price: Some(0.0),
                    acquired_on: Some(String::new()),
                    tags: Some(String::new()),
                    notes: Some(String::new()),
                    ..Default::default()
                },
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(updated["location_detail"], "");
        assert!(updated["barcode"].is_null());
        assert!(updated["price"].is_null());
        assert!(updated["acquired_on"].is_null());
        assert!(updated["tags"].as_array().unwrap().is_empty());
        assert_eq!(updated["notes"], "");
        assert!(app
            .plant_update(
                id,
                PlantChanges {
                    acquired_on: Some("not-a-date".into()),
                    ..Default::default()
                },
            )
            .is_err());
    }
}
