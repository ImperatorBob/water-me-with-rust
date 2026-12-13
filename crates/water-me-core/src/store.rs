use crate::error::{Error, Result};
use crate::model::{
    builtin_species, DuePlant, EventId, Plant, PlantId, Settings, SpeciesProfile, WateringEvent,
};
use chrono::{DateTime, Datelike, Duration, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;

/// Bump this whenever the SQL schema changes and add an ordered migration in
/// [`Store::migrate`].
pub const SCHEMA_VERSION: u32 = 1;

/// SQLite-backed store. All methods take `&self` (rusqlite's `Connection`
/// provides interior mutability), which keeps the core FFI-friendly.
pub struct Store {
    conn: Connection,
}

fn parse_dt(value: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|e| Error::Backup(format!("invalid timestamp '{value}': {e}")))
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(path)?;
        let store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    pub fn in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    pub fn schema_version(&self) -> u32 {
        self.get_meta("schema_version")
            .ok()
            .flatten()
            .and_then(|s| s.parse().ok())
            .unwrap_or(SCHEMA_VERSION)
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS meta (
                key   TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS settings (
                key   TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS plants (
                id         TEXT PRIMARY KEY,
                updated_at TEXT NOT NULL,
                archived   INTEGER NOT NULL DEFAULT 0,
                data       TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS events (
                id          TEXT PRIMARY KEY,
                plant_id    TEXT NOT NULL,
                occurred_at TEXT NOT NULL,
                data        TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_events_plant_time
                ON events(plant_id, occurred_at DESC);
            CREATE TABLE IF NOT EXISTS species (
                key        TEXT PRIMARY KEY,
                updated_at TEXT NOT NULL,
                data       TEXT NOT NULL
            );
            "#,
        )?;

        let version = self
            .get_meta("schema_version")?
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(0);
        if version < SCHEMA_VERSION {
            // Ordered migrations belong here, one per version step.
            self.set_meta("schema_version", &SCHEMA_VERSION.to_string())?;
        }

        // Re-seed built-in species whenever the catalogue grows, so existing
        // installations also get the new entries. User-added species are kept.
        let builtins = builtin_species();
        let expected = builtins.len().to_string();
        if self.get_meta("catalog_version")?.as_deref() != Some(expected.as_str()) {
            for species in builtins {
                self.upsert_species(&species)?;
            }
            self.set_meta("catalog_version", &expected)?;
        }
        Ok(())
    }

    fn get_meta(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row("SELECT value FROM meta WHERE key = ?1", params![key], |r| {
                r.get::<_, String>(0)
            })
            .optional()?)
    }

    fn set_meta(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO meta(key, value) VALUES(?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    /// Monotonic export counter, also used to make backup filenames unique.
    pub fn bump_sequence(&self) -> Result<u64> {
        let next = self
            .get_meta("sequence")?
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0)
            + 1;
        self.set_meta("sequence", &next.to_string())?;
        Ok(next)
    }

    // --- Plants -----------------------------------------------------------

    pub fn upsert_plant(&self, plant: &Plant) -> Result<()> {
        let data = serde_json::to_string(plant)?;
        self.conn.execute(
            "INSERT INTO plants(id, updated_at, archived, data) VALUES(?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET
                updated_at = excluded.updated_at,
                archived   = excluded.archived,
                data       = excluded.data",
            params![
                plant.id.to_string(),
                plant.updated_at.to_rfc3339(),
                i64::from(plant.archived),
                data
            ],
        )?;
        Ok(())
    }

    pub fn plant(&self, id: PlantId) -> Result<Option<Plant>> {
        let data: Option<String> = self
            .conn
            .query_row(
                "SELECT data FROM plants WHERE id = ?1",
                params![id.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        match data {
            Some(s) => Ok(Some(serde_json::from_str(&s)?)),
            None => Ok(None),
        }
    }

    fn query_plants(&self, where_clause: &str) -> Result<Vec<Plant>> {
        let sql = format!(
            "SELECT data FROM plants {where_clause}
             ORDER BY json_extract(data, '$.name') COLLATE NOCASE"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut plants = Vec::new();
        for row in rows {
            plants.push(serde_json::from_str(&row?)?);
        }
        Ok(plants)
    }

    pub fn plants(&self, include_archived: bool) -> Result<Vec<Plant>> {
        if include_archived {
            self.query_plants("")
        } else {
            self.query_plants("WHERE archived = 0")
        }
    }

    pub fn all_plants(&self) -> Result<Vec<Plant>> {
        self.plants(true)
    }

    pub fn find_plant_by_name(&self, needle: &str) -> Result<Vec<Plant>> {
        let mut stmt = self.conn.prepare(
            "SELECT data FROM plants
             WHERE archived = 0
               AND lower(json_extract(data, '$.name')) LIKE '%' || lower(?1) || '%'
             ORDER BY json_extract(data, '$.name') COLLATE NOCASE",
        )?;
        let rows = stmt.query_map(params![needle], |r| r.get::<_, String>(0))?;
        let mut plants = Vec::new();
        for row in rows {
            plants.push(serde_json::from_str(&row?)?);
        }
        Ok(plants)
    }

    /// Resolve a user-supplied identifier: exact UUID wins, otherwise a
    /// case-insensitive substring match on the plant name.
    pub fn find_plant(&self, needle: &str) -> Result<Vec<Plant>> {
        if let Ok(id) = uuid::Uuid::parse_str(needle) {
            if let Some(plant) = self.plant(id)? {
                return Ok(vec![plant]);
            }
        }
        self.find_plant_by_name(needle)
    }

    // --- Watering events --------------------------------------------------

    pub fn add_event(&self, event: &WateringEvent) -> Result<()> {
        let data = serde_json::to_string(event)?;
        self.conn.execute(
            "INSERT OR REPLACE INTO events(id, plant_id, occurred_at, data)
             VALUES(?1, ?2, ?3, ?4)",
            params![
                event.id.to_string(),
                event.plant_id.to_string(),
                event.occurred_at.to_rfc3339(),
                data
            ],
        )?;
        Ok(())
    }

    pub fn event_exists(&self, id: EventId) -> Result<bool> {
        Ok(self
            .conn
            .query_row(
                "SELECT 1 FROM events WHERE id = ?1",
                params![id.to_string()],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    pub fn events(&self, plant_id: Option<PlantId>, limit: usize) -> Result<Vec<WateringEvent>> {
        let mut out = Vec::new();
        match plant_id {
            Some(id) => {
                let mut stmt = self.conn.prepare(
                    "SELECT data FROM events WHERE plant_id = ?1
                     ORDER BY occurred_at DESC LIMIT ?2",
                )?;
                let rows = stmt.query_map(params![id.to_string(), limit as i64], |r| {
                    r.get::<_, String>(0)
                })?;
                for row in rows {
                    out.push(serde_json::from_str(&row?)?);
                }
            }
            None => {
                let mut stmt = self
                    .conn
                    .prepare("SELECT data FROM events ORDER BY occurred_at DESC LIMIT ?1")?;
                let rows = stmt.query_map(params![limit as i64], |r| r.get::<_, String>(0))?;
                for row in rows {
                    out.push(serde_json::from_str(&row?)?);
                }
            }
        }
        Ok(out)
    }

    pub fn all_events(&self) -> Result<Vec<WateringEvent>> {
        let mut stmt = self
            .conn
            .prepare("SELECT data FROM events ORDER BY occurred_at")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(&row?)?);
        }
        Ok(out)
    }

    pub fn last_watered(&self, plant_id: PlantId) -> Result<Option<DateTime<Utc>>> {
        let value: Option<String> = self
            .conn
            .query_row(
                "SELECT occurred_at FROM events WHERE plant_id = ?1
                 ORDER BY occurred_at DESC LIMIT 1",
                params![plant_id.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        value.map(|v| parse_dt(&v)).transpose()
    }

    /// Last event that included fertilizing.
    pub fn last_fertilized(&self, plant_id: PlantId) -> Result<Option<DateTime<Utc>>> {
        let value: Option<String> = self
            .conn
            .query_row(
                "SELECT occurred_at FROM events WHERE plant_id = ?1
                   AND json_extract(data, '$.fertilized') = 1
                 ORDER BY occurred_at DESC LIMIT 1",
                params![plant_id.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        value.map(|v| parse_dt(&v)).transpose()
    }

    /// Plants whose fertilizing interval has elapsed (never fertilized = due).
    pub fn fertilizer_due(&self, now: DateTime<Utc>) -> Result<Vec<Plant>> {
        let mut out = Vec::new();
        for plant in self.plants(false)? {
            if let Some(days) = plant.fertilizer_interval_days {
                let last = self.last_fertilized(plant.id)?;
                let due = last
                    .map(|t| t + Duration::days(i64::from(days)))
                    .unwrap_or(now);
                if due <= now {
                    out.push(plant);
                }
            }
        }
        Ok(out)
    }

    /// Plants whose next watering date has passed, sorted by due date.
    /// The season is derived from the configured country (hemisphere).
    pub fn due(&self, now: DateTime<Utc>) -> Result<Vec<DuePlant>> {
        let hemisphere =
            crate::catalog::Climate::new(self.settings()?.country.unwrap_or_default(), now.month())
                .hemisphere();
        let mut out = Vec::new();
        for plant in self.plants(false)? {
            let last = self.last_watered(plant.id)?;
            let due_at = plant.schedule.next_due_in(last, now, hemisphere);
            if due_at <= now {
                out.push(DuePlant {
                    days_overdue: (now - due_at).num_days().max(0),
                    plant,
                    last_watered_at: last,
                    due_at,
                });
            }
        }
        out.sort_by_key(|d| d.due_at);
        Ok(out)
    }

    // --- Species catalogue -----------------------------------------------

    pub fn upsert_species(&self, species: &SpeciesProfile) -> Result<()> {
        let data = serde_json::to_string(species)?;
        self.conn.execute(
            "INSERT INTO species(key, updated_at, data) VALUES(?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET
                updated_at = excluded.updated_at,
                data       = excluded.data",
            params![species.key, species.updated_at.to_rfc3339(), data],
        )?;
        Ok(())
    }

    pub fn species(&self) -> Result<Vec<SpeciesProfile>> {
        let mut stmt = self.conn.prepare("SELECT data FROM species ORDER BY key")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(&row?)?);
        }
        Ok(out)
    }

    pub fn species_by_key(&self, key: &str) -> Result<Option<SpeciesProfile>> {
        let data: Option<String> = self
            .conn
            .query_row(
                "SELECT data FROM species WHERE key = ?1",
                params![key],
                |r| r.get(0),
            )
            .optional()?;
        match data {
            Some(s) => Ok(Some(serde_json::from_str(&s)?)),
            None => Ok(None),
        }
    }

    // --- Settings ---------------------------------------------------------

    pub fn settings(&self) -> Result<Settings> {
        let data: Option<String> = self
            .conn
            .query_row("SELECT value FROM settings WHERE key = 'app'", [], |r| {
                r.get(0)
            })
            .optional()?;
        match data {
            Some(s) => Ok(serde_json::from_str(&s)?),
            None => {
                let defaults = Settings::default();
                self.set_settings(&defaults)?;
                Ok(defaults)
            }
        }
    }

    pub fn set_settings(&self, settings: &Settings) -> Result<()> {
        let data = serde_json::to_string(settings)?;
        self.conn.execute(
            "INSERT INTO settings(key, value) VALUES('app', ?1)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![data],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{UnitSystem, WateringEvent};
    use chrono::Duration;

    fn plant(name: &str, interval: u32) -> Plant {
        let mut p = Plant::new(name);
        p.schedule.interval_days = interval;
        p
    }

    #[test]
    fn seeds_catalog_and_tracks_due_plants() {
        let store = Store::in_memory().unwrap();
        assert!(!store.species().unwrap().is_empty());

        let p = plant("Monstera", 7);
        store.upsert_plant(&p).unwrap();
        assert_eq!(
            store.due(Utc::now()).unwrap().len(),
            1,
            "a never-watered plant is due immediately"
        );

        store.add_event(&WateringEvent::new(p.id, 400)).unwrap();
        assert!(store
            .due(Utc::now() + Duration::days(1))
            .unwrap()
            .is_empty());
        assert_eq!(store.due(Utc::now() + Duration::days(8)).unwrap().len(), 1);
    }

    #[test]
    fn settings_round_trip() {
        let store = Store::in_memory().unwrap();
        let mut s = store.settings().unwrap();
        s.unit = UnitSystem::Imperial;
        store.set_settings(&s).unwrap();
        assert_eq!(store.settings().unwrap().unit, UnitSystem::Imperial);
    }

    #[test]
    fn builtin_species_are_reseeded_when_the_catalogue_grows() {
        let path =
            std::env::temp_dir().join(format!("water-me-reseed-{}.db", uuid::Uuid::new_v4()));
        {
            let store = Store::open(&path).unwrap();
            assert_eq!(store.species().unwrap().len(), 25);
            // Simulate a database created with the old 8-species catalogue.
            store.set_meta("catalog_version", "8").unwrap();
            store
                .conn
                .execute("DELETE FROM species WHERE key = 'calathea'", [])
                .unwrap();
            assert_eq!(store.species().unwrap().len(), 24);
        }
        {
            let reopened = Store::open(&path).unwrap();
            assert_eq!(
                reopened.species().unwrap().len(),
                25,
                "reopening must restore missing built-in species"
            );
            assert!(reopened.species_by_key("calathea").unwrap().is_some());
        }
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn fertilizer_due_tracks_fertilizing_events() {
        let store = Store::in_memory().unwrap();
        let mut p = plant("Monstera", 7);
        p.fertilizer_interval_days = Some(30);
        store.upsert_plant(&p).unwrap();
        assert_eq!(store.fertilizer_due(Utc::now()).unwrap().len(), 1);

        let mut event = WateringEvent::new(p.id, 0);
        event.fertilized = true;
        store.add_event(&event).unwrap();
        assert!(store.fertilizer_due(Utc::now()).unwrap().is_empty());
        assert_eq!(
            store
                .fertilizer_due(Utc::now() + Duration::days(31))
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn due_respects_the_configured_hemisphere() {
        let store = Store::in_memory().unwrap();
        let mut p = plant("Monstera", 10);
        p.schedule.seasonal_factors = vec![
            crate::model::SeasonalFactor {
                season: crate::model::Season::Summer,
                interval_multiplier: 0.5,
            },
            crate::model::SeasonalFactor {
                season: crate::model::Season::Winter,
                interval_multiplier: 2.0,
            },
        ];
        store.upsert_plant(&p).unwrap();
        let jan = chrono::DateTime::parse_from_rfc3339("2026-01-15T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut event = WateringEvent::new(p.id, 100);
        event.occurred_at = jan - Duration::days(7);
        store.add_event(&event).unwrap();

        let mut settings = store.settings().unwrap();
        settings.country = Some("DE".to_string());
        store.set_settings(&settings).unwrap();
        let north_due = store.due(jan).unwrap().len();
        settings.country = Some("AU".to_string());
        store.set_settings(&settings).unwrap();
        let south_due = store.due(jan).unwrap().len();
        assert_ne!(north_due, south_due, "hemisphere changes the season factor");
    }

    #[test]
    fn find_plant_accepts_uuid_and_name() {
        let store = Store::in_memory().unwrap();
        let p = plant("Efeutute", 7);
        store.upsert_plant(&p).unwrap();
        assert_eq!(store.find_plant(&p.id.to_string()).unwrap().len(), 1);
        assert_eq!(store.find_plant("efeut").unwrap().len(), 1);
    }
}
