use crate::calendar;
use crate::error::{Error, Result};
use crate::model::{
    builtin_species, DiaryPhoto, DuePlant, DueSpecialCare, EventId, Plant, PlantId, Settings,
    SpecialCareKind, SpecialCareTask, SpeciesProfile, WateringEvent, FERTILIZE_TASK_ID,
};
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use sha2::{Digest, Sha256};
use std::path::Path;

/// Bump this whenever the SQL schema / plant shape changes and add an ordered
/// migration in [`Store::migrate`].
pub const SCHEMA_VERSION: u32 = 8;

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

/// Deterministic UUID for migration-seeded events, so two synced devices that
/// migrate the same plant create the same ids (no duplicate history entries).
pub(crate) fn stable_uuid(parts: &[&str]) -> uuid::Uuid {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update(part.as_bytes());
        hasher.update([0]);
    }
    let digest = hasher.finalize();
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    uuid::Uuid::from_bytes(bytes)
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

        // v2: give every existing plant a four-season profile and a stable
        // base interval. Derived from the catalogue, user-added plants keep
        // their stored interval as base.
        if version < 2 {
            let now = Utc::now();
            let climate = crate::catalog::Climate::new(
                self.settings()?.country.unwrap_or_default(),
                now.month(),
            );
            for mut plant in self.plants(true)? {
                if plant.schedule.base_interval_days.is_some() {
                    continue;
                }
                let care = plant.species_key.as_deref().and_then(crate::catalog::find);
                let base = care
                    .map(|entry| entry.watering_interval_days)
                    .unwrap_or(plant.schedule.interval_days);
                if let Some(entry) = care {
                    plant.schedule.seasonal_factors = crate::catalog::full_seasonal_factors(entry);
                }
                plant.schedule.base_interval_days = Some(base);
                plant.schedule.interval_days = climate.effective_days(&plant.schedule, now.month());
                self.upsert_plant(&plant)?;
            }
            self.set_meta("schema_version", "2")?;
        }
        if version < 3 {
            // v3: air conditioning became a property of the plant (a room with
            // an AC unit, not the whole household). Copy the old global switch
            // once, so existing users keep their intervals. New plants default
            // to indoor without AC.
            let legacy = self.settings()?.air_conditioned;
            if legacy {
                for mut plant in self.plants(true)? {
                    if plant.air_conditioned {
                        continue;
                    }
                    plant.air_conditioned = true;
                    self.upsert_plant(&plant)?;
                }
            }
            let mut settings = self.settings()?;
            // The switch is now legacy: it must not influence any calculation.
            settings.air_conditioned = false;
            self.set_settings(&settings)?;
            self.set_meta("schema_version", "3")?;
        }
        if version < 4 {
            // v4: light became an outdoor watering factor and "heated in
            // winter" shortens the indoor winter interval. Existing plants
            // never had a light value applied (everything was `indirect` by
            // default), so seed it from the species and rebuild the stored
            // seasonal profile once. `updated_at` stays untouched: the profile
            // is derived data, not a user edit.
            for mut plant in self.plants(true)? {
                if let Some(care) = plant.species_key.as_deref().and_then(crate::catalog::find) {
                    plant.light = care.light;
                    let profile = crate::catalog::PlantClimate::from_plant(&plant);
                    plant.schedule.seasonal_factors =
                        crate::catalog::seasonal_factors_for(care, profile);
                }
                // Invariant: year-round outdoor plants have no indoor switches.
                if plant.location.is_year_round_outdoor() {
                    plant.air_conditioned = false;
                    plant.heated_in_winter = false;
                }
                self.upsert_plant(&plant)?;
            }
            self.set_meta("schema_version", "4")?;
        }
        if version < 5 {
            // v5: seed researched Special Care tasks for existing plants with a
            // known species and start their cycle now (deterministic task ids
            // and seed event ids keep synced devices conflict-free). Existing
            // watering/fertilizing data is untouched; `updated_at` stays
            // untouched because the tasks are derived catalogue defaults.
            let now = Utc::now();
            for mut plant in self.plants(true)? {
                if !plant.special_care_tasks.is_empty() {
                    continue;
                }
                let Some(care) = plant.species_key.as_deref().and_then(crate::catalog::find) else {
                    continue;
                };
                let tasks = crate::catalog::default_special_care_tasks(care);
                if tasks.is_empty() {
                    continue;
                }
                plant.special_care_tasks = tasks;
                self.upsert_plant(&plant)?;
                for task in &plant.special_care_tasks {
                    let seed_id =
                        stable_uuid(&["special-care-seed", &plant.id.to_string(), &task.id]);
                    if self.event_exists(seed_id)? {
                        continue;
                    }
                    let mut event = WateringEvent::new(plant.id, 0);
                    event.id = seed_id;
                    event.occurred_at = now;
                    event.created_at = now;
                    event.special_care_task_id = Some(task.id.clone());
                    event.special_care_kind = Some(task.kind);
                    event.seeded = true;
                    self.add_event(&event)?;
                }
            }
            self.set_meta("schema_version", "5")?;
        }
        if version < 6 {
            // v6: the plant diary adds `Plant::diary_photos` (additional
            // photos beside the existing profile `photo_path`). Old single
            // photos stay the profile photo and are shown first in the diary,
            // so nothing needs to be copied. Only malformed/duplicate diary
            // entries from hand-edited backups are normalized here;
            // `updated_at` stays untouched because this is data cleanup, not a
            // user edit.
            for mut plant in self.plants(true)? {
                let before = plant.diary_photos.len();
                let mut seen = std::collections::HashSet::new();
                plant
                    .diary_photos
                    .retain(|photo| !photo.id.trim().is_empty() && seen.insert(photo.id.clone()));
                if plant.diary_photos.len() != before {
                    self.upsert_plant(&plant)?;
                }
            }
            self.set_meta("schema_version", "6")?;
        }
        if version < 7 {
            // v7: optional pot data (height/material/drainage/substrate) for
            // the watering recommendation. Existing plants keep their legacy
            // `pot_size_cm` (diameter) and get `None` for all new fields via
            // serde defaults; out-of-range legacy diameters are cleared or
            // clamped without touching `updated_at`.
            for mut plant in self.plants(true)? {
                let normalized = plant
                    .pot_size_cm
                    .filter(|value| *value >= 3)
                    .map(|value| value.min(100));
                if plant.pot_size_cm != normalized {
                    plant.pot_size_cm = normalized;
                    self.upsert_plant(&plant)?;
                }
            }
            self.set_meta("schema_version", "7")?;
        }
        if version < 8 {
            // v8: repair missing baseline events for catalogue Special Care
            // tasks and configured fertilizing cycles. Older sync files or
            // imports could carry the task definitions (plant JSON) without
            // their seeded completion events, which made every single plant
            // show the Special Care button immediately. Deterministic seed
            // ids keep devices convergent; `updated_at` stays untouched.
            self.repair_missing_care_baselines(Utc::now())?;
            self.set_meta("schema_version", "8")?;
        }
        if version < SCHEMA_VERSION {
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

        // Monthly recalculation on every open (app start): a new month or a
        // changed country updates the effective interval of every plant.
        self.refresh_schedules(Utc::now())?;
        Ok(())
    }

    /// Recompute `interval_days` from each plant's seasonal profile for the
    /// current country + month. Returns the number of changed plants. Does not
    /// touch `updated_at` (derived data, no sync churn).
    pub fn refresh_schedules(&self, now: DateTime<Utc>) -> Result<usize> {
        let mut changed = 0usize;
        for mut plant in self.plants(true)? {
            if plant.schedule.base_interval_days.is_none() {
                continue; // legacy plant without a profile
            }
            let climate = self.climate_for(&plant, now)?;
            let effective = climate.effective_days(&plant.schedule, now.month());
            if plant.schedule.interval_days != effective {
                plant.schedule.interval_days = effective;
                self.upsert_plant(&plant)?;
                changed += 1;
            }
        }
        Ok(changed)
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

    /// All real watering events of one plant (fertilizing and special-care
    /// completions excluded), newest first. Used by the diary, which filters
    /// synthetic baseline seeds and keeps the latest five.
    pub fn watering_events(&self, plant_id: PlantId) -> Result<Vec<WateringEvent>> {
        let mut stmt = self.conn.prepare(
            "SELECT data FROM events WHERE plant_id = ?1
               AND COALESCE(json_extract(data, '$.fertilized'), 0) = 0
               AND json_extract(data, '$.special_care_task_id') IS NULL
             ORDER BY occurred_at DESC",
        )?;
        let rows = stmt.query_map(params![plant_id.to_string()], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(&row?)?);
        }
        Ok(out)
    }

    /// All special-care completion events of one plant (including the
    /// virtual fertilizing task), newest first. Used by the diary.
    pub fn special_care_events(&self, plant_id: PlantId) -> Result<Vec<WateringEvent>> {
        let mut stmt = self.conn.prepare(
            "SELECT data FROM events WHERE plant_id = ?1
               AND (COALESCE(json_extract(data, '$.fertilized'), 0) = 1
                    OR json_extract(data, '$.special_care_task_id') IS NOT NULL)
             ORDER BY occurred_at DESC",
        )?;
        let rows = stmt.query_map(params![plant_id.to_string()], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(&row?)?);
        }
        Ok(out)
    }

    /// Last real watering. Fertilizing-only events (`fertilized = true`) are
    /// excluded: they do not wet the soil and must not reset the watering
    /// cycle, so an initial "last fertilized" date stays independent.
    /// Ordered by insertion time (`created_at`) so an append-only correction
    /// of the last watering date also wins over an earlier seeded event.
    pub fn last_watered(&self, plant_id: PlantId) -> Result<Option<DateTime<Utc>>> {
        let value: Option<String> = self
            .conn
            .query_row(
                "SELECT occurred_at FROM events WHERE plant_id = ?1
                    AND COALESCE(json_extract(data, '$.fertilized'), 0) = 0
                    AND json_extract(data, '$.special_care_task_id') IS NULL
                  ORDER BY COALESCE(julianday(json_extract(data, '$.created_at')),
                                    julianday(occurred_at)) DESC,
                           rowid DESC,
                           occurred_at DESC
                  LIMIT 1",
                params![plant_id.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        value.map(|v| parse_dt(&v)).transpose()
    }

    /// Last event that included fertilizing. Ordered by insertion time for the
    /// same reason as [`Store::last_watered`].
    pub fn last_fertilized(&self, plant_id: PlantId) -> Result<Option<DateTime<Utc>>> {
        let value: Option<String> = self
            .conn
            .query_row(
                "SELECT occurred_at FROM events WHERE plant_id = ?1
                   AND json_extract(data, '$.fertilized') = 1
                 ORDER BY COALESCE(julianday(json_extract(data, '$.created_at')),
                                   julianday(occurred_at)) DESC,
                          rowid DESC,
                          occurred_at DESC
                 LIMIT 1",
                params![plant_id.to_string()],
                |r| r.get(0),
            )
            .optional()?;
        value.map(|v| parse_dt(&v)).transpose()
    }

    /// Last completion of one special-care task. Ordered by insertion time so
    /// an append-only correction wins over an earlier seeded event.
    pub fn last_special_care_done(
        &self,
        plant_id: PlantId,
        task_id: &str,
    ) -> Result<Option<DateTime<Utc>>> {
        let value: Option<String> = self
            .conn
            .query_row(
                "SELECT occurred_at FROM events WHERE plant_id = ?1
                   AND json_extract(data, '$.special_care_task_id') = ?2
                 ORDER BY COALESCE(julianday(json_extract(data, '$.created_at')),
                                   julianday(occurred_at)) DESC,
                          rowid DESC,
                          occurred_at DESC
                 LIMIT 1",
                params![plant_id.to_string(), task_id],
                |r| r.get(0),
            )
            .optional()?;
        value.map(|v| parse_dt(&v)).transpose()
    }

    /// How many days before its due date the "fertilize" action is offered.
    /// Fertilizing is rare, so the button stays hidden for the rest of the
    /// cycle; an early fertilization can be recorded in the edit dialog.
    pub const FERTILIZER_LEAD_DAYS: i64 = 3;

    /// Plants whose fertilizing interval has elapsed (never fertilized = due).
    /// During an active care pause nothing is reported as due; on the return
    /// day everything that fell due in the meantime shows up bundled.
    pub fn fertilizer_due(&self, now: DateTime<Utc>) -> Result<Vec<Plant>> {
        if !self.settings()?.special_care_enabled {
            return Ok(Vec::new());
        }
        if self.active_care_pause(now)?.is_some() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for plant in self.plants(false)? {
            if plant.fertilizer_interval_days.is_none() {
                continue;
            }
            let last = self.last_fertilized(plant.id)?;
            if let Some(due) = plant.fertilizer_due_at(last, now) {
                if due <= now {
                    out.push(plant);
                }
            }
        }
        Ok(out)
    }

    /// All special-care tasks that are currently offered: the fertilizing
    /// cycle within [`FERTILIZER_LEAD_DAYS`](Self::FERTILIZER_LEAD_DAYS) and
    /// every enabled extra task whose due date has arrived. Empty in
    /// watering-only mode and during an active care pause. Sorted by due date
    /// (then plant name), so the UI can open the first task first.
    pub fn special_care_due(&self, now: DateTime<Utc>) -> Result<Vec<DueSpecialCare>> {
        if !self.settings()?.special_care_enabled {
            return Ok(Vec::new());
        }
        if self.active_care_pause(now)?.is_some() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for plant in self.plants(false)? {
            let climate = self.climate_for(&plant, now)?;
            let hemisphere = climate.hemisphere();
            let last_fed = self.last_fertilized(plant.id)?;
            // "Später erinnern" must actually postpone the reminder: while
            // the snooze date is in the future the task stays hidden (the
            // usual 3-day lead window would otherwise show it right away).
            let fertilizer_snooze_active = plant
                .fertilizer_snoozed_until
                .is_some_and(|date| date > calendar::local_date(now));
            if let Some(due_at) = plant.fertilizer_due_at(last_fed, now) {
                if !fertilizer_snooze_active
                    && due_at <= now + Duration::days(Self::FERTILIZER_LEAD_DAYS)
                {
                    out.push(DueSpecialCare {
                        plant_id: plant.id,
                        plant_name: plant.name.clone(),
                        room: plant.room.clone(),
                        species_key: plant.species_key.clone(),
                        task_id: FERTILIZE_TASK_ID.to_string(),
                        kind: SpecialCareKind::Fertilize,
                        custom_name: String::new(),
                        stored_instructions: String::new(),
                        due_at,
                        last_done_at: last_fed,
                        days_overdue: calendar::days_overdue(due_at, now),
                        effective_days: plant.fertilizer_interval_days.unwrap_or(0),
                        snoozed_until: plant.fertilizer_snoozed_until,
                    });
                }
            }
            for task in &plant.special_care_tasks {
                if !task.enabled || task.kind == SpecialCareKind::Fertilize {
                    continue;
                }
                let last = self.last_special_care_done(plant.id, &task.id)?;
                let due_at = task.next_due_in(last, now, hemisphere);
                if due_at <= now {
                    out.push(DueSpecialCare {
                        plant_id: plant.id,
                        plant_name: plant.name.clone(),
                        room: plant.room.clone(),
                        species_key: plant.species_key.clone(),
                        task_id: task.id.clone(),
                        kind: task.kind,
                        custom_name: task.name.clone(),
                        stored_instructions: task.instructions.clone(),
                        due_at,
                        last_done_at: last,
                        days_overdue: calendar::days_overdue(due_at, now),
                        effective_days: task.effective_interval_days_in(now.month(), hemisphere),
                        snoozed_until: task.snoozed_until,
                    });
                }
            }
        }
        out.sort_by(|a, b| {
            a.due_at
                .cmp(&b.due_at)
                .then_with(|| {
                    a.plant_name
                        .to_lowercase()
                        .cmp(&b.plant_name.to_lowercase())
                })
                .then_with(|| a.task_id.cmp(&b.task_id))
        });
        Ok(out)
    }

    /// Record a special-care completion as an append-only event. `"fertilize"`
    /// maps to the existing fertilizing event (`fertilized = true`); any other
    /// id must belong to one of the plant's tasks. Clears that task's snooze.
    pub fn complete_special_care(
        &self,
        plant_id: PlantId,
        task_id: &str,
        notes: &str,
    ) -> Result<WateringEvent> {
        let mut plant = self
            .plant(plant_id)?
            .ok_or_else(|| Error::NotFound(plant_id.to_string()))?;
        let mut event = WateringEvent::new(plant_id, 0);
        event.notes = notes.to_string();
        let was_snoozed = if task_id == FERTILIZE_TASK_ID {
            event.fertilized = true;
            plant.fertilizer_snoozed_until.take().is_some()
        } else {
            let task = plant
                .special_care_tasks
                .iter_mut()
                .find(|task| task.id == task_id)
                .ok_or_else(|| Error::NotFound(format!("care task {task_id}")))?;
            event.special_care_task_id = Some(task.id.clone());
            event.special_care_kind = Some(task.kind);
            task.snoozed_until.take().is_some()
        };
        if was_snoozed {
            plant.touch();
            self.upsert_plant(&plant)?;
        }
        self.add_event(&event)?;
        Ok(event)
    }

    /// Postpone one special-care task by `days` without recording it as done.
    pub fn snooze_special_care(
        &self,
        plant_id: PlantId,
        task_id: &str,
        days: u32,
        now: DateTime<Utc>,
    ) -> Result<Plant> {
        let mut plant = self
            .plant(plant_id)?
            .ok_or_else(|| Error::NotFound(plant_id.to_string()))?;
        let days = days.clamp(Self::SNOOZE_MIN_DAYS, Self::SNOOZE_MAX_DAYS) as i64;
        let until = calendar::local_date(now) + Duration::days(days);
        if task_id == FERTILIZE_TASK_ID {
            if plant.fertilizer_interval_days.is_none() {
                return Err(Error::NotFound(format!("care task {task_id}")));
            }
            plant.fertilizer_snoozed_until = Some(until);
        } else {
            let task = plant
                .special_care_tasks
                .iter_mut()
                .find(|task| task.id == task_id)
                .ok_or_else(|| Error::NotFound(format!("care task {task_id}")))?;
            task.snoozed_until = Some(until);
        }
        plant.touch();
        self.upsert_plant(&plant)?;
        Ok(plant)
    }

    /// Add a user-defined or extra built-in care task to a plant.
    pub fn add_special_care_task(
        &self,
        plant_id: PlantId,
        kind: SpecialCareKind,
        name: &str,
        interval_days: u32,
        instructions: &str,
    ) -> Result<Plant> {
        if kind == SpecialCareKind::Fertilize {
            return Err(Error::Invalid(
                "fertilizing is configured via the plant's fertilizer interval".into(),
            ));
        }
        if interval_days == 0 {
            return Err(Error::Invalid("interval_days must be at least 1".into()));
        }
        let mut plant = self
            .plant(plant_id)?
            .ok_or_else(|| Error::NotFound(plant_id.to_string()))?;
        let id = uuid::Uuid::new_v4().to_string();
        let mut task = SpecialCareTask::new(
            id,
            kind,
            interval_days,
            crate::catalog::default_task_seasonal_factors(kind),
        );
        if kind == SpecialCareKind::Custom {
            if name.trim().is_empty() {
                return Err(Error::Invalid("custom tasks need a name".into()));
            }
            task.name = name.trim().to_string();
        }
        task.instructions = instructions.trim().to_string();
        plant.special_care_tasks.push(task);
        plant.touch();
        self.upsert_plant(&plant)?;
        Ok(plant)
    }

    /// Update a task's interval, enabled state and (for custom tasks) name /
    /// instructions. Built-in tasks keep their localized title; a non-empty
    /// `instructions` overrides the catalogue default, an empty value resets it.
    pub fn update_special_care_task(
        &self,
        plant_id: PlantId,
        task_id: &str,
        name: &str,
        interval_days: u32,
        instructions: &str,
        enabled: bool,
    ) -> Result<Plant> {
        if interval_days == 0 {
            return Err(Error::Invalid("interval_days must be at least 1".into()));
        }
        let mut plant = self
            .plant(plant_id)?
            .ok_or_else(|| Error::NotFound(plant_id.to_string()))?;
        let task = plant
            .special_care_tasks
            .iter_mut()
            .find(|task| task.id == task_id)
            .ok_or_else(|| Error::NotFound(format!("care task {task_id}")))?;
        if task.kind == SpecialCareKind::Custom {
            if name.trim().is_empty() {
                return Err(Error::Invalid("custom tasks need a name".into()));
            }
            task.name = name.trim().to_string();
            task.instructions = instructions.trim().to_string();
        } else {
            // Built-in tasks use the localized catalogue instructions; an
            // explicit override is stored, and an empty value resets to the
            // default text.
            task.instructions = instructions.trim().to_string();
        }
        task.interval_days = interval_days;
        task.enabled = enabled;
        plant.touch();
        self.upsert_plant(&plant)?;
        Ok(plant)
    }

    /// Remove one extra care task from a plant (history events stay).
    pub fn remove_special_care_task(&self, plant_id: PlantId, task_id: &str) -> Result<Plant> {
        let mut plant = self
            .plant(plant_id)?
            .ok_or_else(|| Error::NotFound(plant_id.to_string()))?;
        let before = plant.special_care_tasks.len();
        plant.special_care_tasks.retain(|task| task.id != task_id);
        if plant.special_care_tasks.len() == before {
            return Err(Error::NotFound(format!("care task {task_id}")));
        }
        plant.touch();
        self.upsert_plant(&plant)?;
        Ok(plant)
    }

    /// Device-local switch: `false` = watering-only mode, Special Care never
    /// appears (including fertilizing); existing task data stays intact.
    pub fn set_special_care_enabled(&self, enabled: bool) -> Result<Settings> {
        let mut settings = self.settings()?;
        settings.special_care_enabled = enabled;
        self.set_settings(&settings)?;
        Ok(settings)
    }

    /// Ensure every plant with catalogue default Special Care tasks (or a
    /// configured fertilizing cycle) has at least one baseline completion
    /// event for it. Missing baselines would otherwise make every task due
    /// immediately. Seeded events are synthetic (`seeded = true`), carry
    /// deterministic UUIDs so repeated runs and synced devices converge, and
    /// never touch `updated_at`. Returns the number of inserted events.
    pub fn repair_missing_care_baselines(&self, now: DateTime<Utc>) -> Result<usize> {
        let mut added = 0usize;
        for plant in self.plants(true)? {
            if plant.fertilizer_interval_days.is_some() && self.last_fertilized(plant.id)?.is_none()
            {
                let seed_id = stable_uuid(&["fertilize-seed", &plant.id.to_string()]);
                if !self.event_exists(seed_id)? {
                    let mut event = WateringEvent::new(plant.id, 0);
                    event.id = seed_id;
                    event.occurred_at = now;
                    event.created_at = now;
                    event.fertilized = true;
                    event.seeded = true;
                    self.add_event(&event)?;
                    added += 1;
                }
            }
            for task in &plant.special_care_tasks {
                if task.kind == SpecialCareKind::Fertilize || !task.id.starts_with("default:") {
                    continue;
                }
                if self.last_special_care_done(plant.id, &task.id)?.is_some() {
                    continue;
                }
                let seed_id = stable_uuid(&["special-care-seed", &plant.id.to_string(), &task.id]);
                if self.event_exists(seed_id)? {
                    continue;
                }
                let mut event = WateringEvent::new(plant.id, 0);
                event.id = seed_id;
                event.occurred_at = now;
                event.created_at = now;
                event.special_care_task_id = Some(task.id.clone());
                event.special_care_kind = Some(task.kind);
                event.seeded = true;
                self.add_event(&event)?;
                added += 1;
            }
        }
        Ok(added)
    }

    /// Device-local switch for the plant diary (#15). Default off because
    /// diary photos add local storage and sync traffic.
    pub fn set_diary_enabled(&self, enabled: bool) -> Result<Settings> {
        let mut settings = self.settings()?;
        settings.diary_enabled = enabled;
        self.set_settings(&settings)?;
        Ok(settings)
    }

    /// Device-local switch for the optional collection fields (#20): exact
    /// location, barcode, price, purchase date, tags and general notes plus
    /// the statistics button. Off by default; the stored plant data itself is
    /// untouched and keeps syncing regardless of the switch.
    pub fn set_extra_fields_enabled(&self, enabled: bool) -> Result<Settings> {
        let mut settings = self.settings()?;
        settings.extra_fields_enabled = enabled;
        self.set_settings(&settings)?;
        Ok(settings)
    }

    // --- Plant diary photos ----------------------------------------------

    /// Add one diary photo (max. [`crate::diary::MAX_DIARY_PHOTOS`] visible
    /// photos per plant, profile photo included). Returns the updated plant.
    pub fn add_diary_photo(&self, plant_id: PlantId, path: &str) -> Result<Plant> {
        let path = path.trim();
        if path.is_empty() {
            return Err(Error::Invalid("photo path must not be empty".into()));
        }
        let mut plant = self
            .plant(plant_id)?
            .ok_or_else(|| Error::NotFound(plant_id.to_string()))?;
        if crate::diary::photos_for(&plant).len() >= crate::diary::MAX_DIARY_PHOTOS {
            return Err(Error::Invalid(format!(
                "diary photo limit of {} reached",
                crate::diary::MAX_DIARY_PHOTOS
            )));
        }
        plant.diary_photos.push(DiaryPhoto::new(path));
        plant.touch();
        self.upsert_plant(&plant)?;
        Ok(plant)
    }

    /// Remove a diary photo. `"profile"` removes the current profile photo
    /// (and any diary entry pointing at the same file); the UI asks for
    /// confirmation first because this is the plant's card photo.
    pub fn remove_diary_photo(&self, plant_id: PlantId, photo_id: &str) -> Result<Plant> {
        let mut plant = self
            .plant(plant_id)?
            .ok_or_else(|| Error::NotFound(plant_id.to_string()))?;
        if photo_id == crate::diary::PROFILE_PHOTO_ID {
            let Some(removed_path) = plant.photo_path.take() else {
                return Ok(plant);
            };
            plant
                .diary_photos
                .retain(|photo| photo.path.as_deref() != Some(removed_path.as_str()));
        } else {
            let before = plant.diary_photos.len();
            plant.diary_photos.retain(|photo| photo.id != photo_id);
            if plant.diary_photos.len() == before {
                return Err(Error::NotFound(format!("diary photo {photo_id}")));
            }
        }
        plant.touch();
        self.upsert_plant(&plant)?;
        Ok(plant)
    }

    /// Make one of the diary photos the plant's profile photo. The previous
    /// profile photo is kept (as a diary photo if it was not already one), so
    /// no photo is lost; the promoted photo stays in the diary list but is
    /// hidden from the visible list while it is the profile photo.
    pub fn set_diary_profile_photo(&self, plant_id: PlantId, photo_id: &str) -> Result<Plant> {
        if photo_id == crate::diary::PROFILE_PHOTO_ID {
            return self
                .plant(plant_id)?
                .ok_or_else(|| Error::NotFound(plant_id.to_string()));
        }
        let mut plant = self
            .plant(plant_id)?
            .ok_or_else(|| Error::NotFound(plant_id.to_string()))?;
        let target_path = plant
            .diary_photos
            .iter()
            .find(|photo| photo.id == photo_id)
            .and_then(|photo| photo.path.as_deref())
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(str::to_string)
            .ok_or_else(|| Error::NotFound(format!("diary photo {photo_id}")))?;
        if plant.photo_path.as_deref() == Some(target_path.as_str()) {
            return Ok(plant);
        }
        if let Some(old_path) = plant
            .photo_path
            .take()
            .filter(|path| !path.trim().is_empty())
        {
            let old_path = old_path.trim().to_string();
            let already_stored = plant
                .diary_photos
                .iter()
                .any(|photo| photo.path.as_deref() == Some(old_path.as_str()));
            if !already_stored {
                let mut previous = DiaryPhoto::new(old_path);
                previous.added_at = plant.created_at;
                plant.diary_photos.push(previous);
            }
        }
        plant.photo_path = Some(target_path);
        plant.touch();
        self.upsert_plant(&plant)?;
        Ok(plant)
    }

    /// Plants whose next watering date has passed, sorted by due date.
    /// The interval is recomputed from the plant's seasonal profile for the
    /// configured country + current month, so a country change takes effect
    /// immediately.
    pub fn due(&self, now: DateTime<Utc>) -> Result<Vec<DuePlant>> {
        if self.active_care_pause(now)?.is_some() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for plant in self.plants(false)? {
            let last = self.last_watered(plant.id)?;
            let climate = self.climate_for(&plant, now)?;
            let days = climate.effective_days(&plant.schedule, now.month());
            let due_at = plant.due_at(last, days, now);
            if due_at <= now {
                out.push(DuePlant {
                    days_overdue: calendar::days_overdue(due_at, now),
                    plant,
                    last_watered_at: last,
                    due_at,
                });
            }
        }
        out.sort_by_key(|d| d.due_at);
        Ok(out)
    }

    /// Snooze window: the UI offers "postpone watering" by 1 to 10 days.
    pub const SNOOZE_MIN_DAYS: u32 = 1;
    pub const SNOOZE_MAX_DAYS: u32 = 10;

    /// Postpone the next watering by `days` (clamped to
    /// [`SNOOZE_MIN_DAYS`](Self::SNOOZE_MIN_DAYS)..=[`SNOOZE_MAX_DAYS`](Self::SNOOZE_MAX_DAYS))
    /// without recording a watering: the soil is still wet, so the cycle must
    /// not start over. The plant is due again after that many days; watering
    /// clears the snooze.
    pub fn snooze(&self, plant_id: PlantId, days: u32, now: DateTime<Utc>) -> Result<Plant> {
        let mut plant = self
            .plant(plant_id)?
            .ok_or_else(|| Error::NotFound(plant_id.to_string()))?;
        let days = days.clamp(Self::SNOOZE_MIN_DAYS, Self::SNOOZE_MAX_DAYS) as i64;
        plant.snoozed_until = Some(calendar::local_date(now) + Duration::days(days));
        plant.touch();
        self.upsert_plant(&plant)?;
        Ok(plant)
    }

    /// Drop an explicit snooze, e.g. after the plant was actually watered.
    pub fn clear_snooze(&self, plant_id: PlantId) -> Result<Option<Plant>> {
        let mut plant = match self.plant(plant_id)? {
            Some(plant) => plant,
            None => return Ok(None),
        };
        if plant.snoozed_until.is_none() {
            return Ok(Some(plant));
        }
        plant.snoozed_until = None;
        plant.touch();
        self.upsert_plant(&plant)?;
        Ok(Some(plant))
    }

    // --- Adaptive interval ------------------------------------------------

    /// Days between consecutive real waterings (oldest first). Multiple
    /// events on the same day collapse into one, so an accidental double
    /// watering does not look like a pattern; fertilizing is ignored and
    /// waterings before `trend_baseline_at` are already baked into the
    /// interval, so they are skipped.
    pub fn watering_gaps(&self, plant_id: PlantId) -> Result<Vec<i64>> {
        let baseline = self
            .plant(plant_id)?
            .and_then(|plant| plant.trend_baseline_at);
        let events = self.events(Some(plant_id), 200)?;
        let mut days: Vec<i64> = events
            .iter()
            .filter(|event| event.is_watering())
            .filter(|event| baseline.map_or(true, |since| event.occurred_at > since))
            .map(|event| event.occurred_at.timestamp().div_euclid(86_400))
            .collect();
        days.sort_unstable();
        days.dedup();
        Ok(crate::trend::gaps_from_days(&days))
    }

    /// Compare the actual watering rhythm with the planned cycle. Returns a
    /// proposal once the last three waterings drifted in the same direction
    /// (see [`crate::trend`]); `None` means "as planned" or "not conclusive".
    pub fn interval_trend(&self, plant_id: PlantId) -> Result<Option<crate::trend::IntervalTrend>> {
        let plant = match self.plant(plant_id)? {
            Some(plant) => plant,
            None => return Ok(None),
        };
        let gaps = self.watering_gaps(plant_id)?;
        let planned = plant.schedule.interval_days;
        let base = plant.schedule.base_interval_days.unwrap_or(planned);
        Ok(crate::trend::analyse(&gaps, planned, base))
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

    /// Set or clear the vacation / care pause. `until` is the return date:
    /// while today is before it, `due`/`fertilizer_due` report nothing and
    /// reminders stay quiet. Plants themselves are not modified, so their
    /// `updated_at` stays untouched and no sync churn is caused.
    pub fn set_care_pause_until(&self, until: Option<NaiveDate>) -> Result<Settings> {
        let mut settings = self.settings()?;
        settings.care_pause_until = until;
        self.set_settings(&settings)?;
        Ok(settings)
    }

    /// Return the return date while a care pause is active, otherwise `None`.
    /// A stored date in the past is treated as expired without rewriting it.
    pub fn active_care_pause(&self, now: DateTime<Utc>) -> Result<Option<NaiveDate>> {
        Ok(self
            .settings()?
            .care_pause_until
            .filter(|until| calendar::local_date(now) < *until))
    }

    /// Climate context for the current device settings. Indoor, without air
    /// conditioning: the location and the AC flag live on the plant now, so
    /// anything plant-specific must use [`Store::climate_for`].
    pub fn climate_at(&self, now: DateTime<Utc>) -> Result<crate::catalog::Climate> {
        let settings = self.settings()?;
        Ok(crate::catalog::Climate::for_plant(
            settings.country.unwrap_or_default(),
            now.month(),
            crate::catalog::PlantClimate::default(),
            false,
        ))
    }

    /// Climate for **one plant**: its own location, light, heating and
    /// air-conditioning flags, the country/zone from the device settings.
    pub fn climate_for(
        &self,
        plant: &crate::model::Plant,
        now: DateTime<Utc>,
    ) -> Result<crate::catalog::Climate> {
        let settings = self.settings()?;
        Ok(crate::catalog::Climate::for_plant(
            settings.country.unwrap_or_default(),
            now.month(),
            crate::catalog::PlantClimate::from_plant(plant),
            plant.air_conditioned,
        ))
    }

    /// Where a plant stands, its light, whether the room is heated in winter
    /// and whether it is air-conditioned. Rewrites the plant's seasonal profile
    /// (outdoor evaporation/rest, light, winter heating) and the derived
    /// interval immediately, so the list does not wait for the next month tick.
    /// `updated_at` is touched because this is user data, not a derived refresh.
    pub fn set_plant_profile(
        &self,
        plant_id: PlantId,
        profile: crate::catalog::PlantClimate,
        air_conditioned: bool,
        now: DateTime<Utc>,
    ) -> Result<Plant> {
        let mut plant = self
            .plant(plant_id)?
            .ok_or_else(|| Error::NotFound(plant_id.to_string()))?;
        plant.location = profile.location;
        plant.light = profile.light;
        plant.heated_in_winter =
            profile.heated_in_winter && !profile.location.is_year_round_outdoor();
        plant.air_conditioned = air_conditioned && !profile.location.is_outdoor();
        if let Some(care) = plant.species_key.as_deref().and_then(crate::catalog::find) {
            let normalized = crate::catalog::PlantClimate::from_plant(&plant);
            plant.schedule.seasonal_factors =
                crate::catalog::seasonal_factors_for(care, normalized);
        }
        let climate = self.climate_for(&plant, now)?;
        plant.schedule.interval_days = climate.effective_days(&plant.schedule, now.month());
        plant.touch();
        self.upsert_plant(&plant)?;
        Ok(plant)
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
    fn location_and_air_conditioning_are_per_plant() {
        use crate::catalog::PlantClimate;
        use crate::model::{LightLevel, PlantLocation};
        use chrono::TimeZone;
        let store = Store::in_memory().unwrap();
        let care = crate::catalog::find("monstera").unwrap();

        let mut indoor = plant("Zimmer", 10);
        indoor.species_key = Some("monstera".to_string());
        indoor.schedule.base_interval_days = Some(10);
        indoor.schedule.seasonal_factors = crate::catalog::full_seasonal_factors(care);
        store.upsert_plant(&indoor).unwrap();

        let mut outdoor = plant("Balkon", 10);
        outdoor.species_key = Some("monstera".to_string());
        outdoor.schedule.base_interval_days = Some(10);
        outdoor.location = PlantLocation::OutdoorYearRound;
        outdoor.light = LightLevel::Direct;
        outdoor.schedule.seasonal_factors = crate::catalog::seasonal_factors_for(
            care,
            PlantClimate::new(PlantLocation::OutdoorYearRound, LightLevel::Direct, false),
        );
        store.upsert_plant(&outdoor).unwrap();

        let profile = |location, light, heated| PlantClimate::new(location, light, heated);

        // Summer: the air-conditioned room keeps a longer interval than the
        // sun-exposed balcony of the same species.
        let summer = Utc.with_ymd_and_hms(2026, 7, 15, 12, 0, 0).unwrap();
        let cooled = store
            .set_plant_profile(
                indoor.id,
                profile(PlantLocation::Indoor, LightLevel::Indirect, false),
                true,
                summer,
            )
            .unwrap();
        let sun = store
            .set_plant_profile(
                outdoor.id,
                profile(PlantLocation::OutdoorYearRound, LightLevel::Direct, false),
                false,
                summer,
            )
            .unwrap();
        assert!(
            cooled.schedule.interval_days > sun.schedule.interval_days,
            "A/C room {} days vs. outdoor {} days in summer",
            cooled.schedule.interval_days,
            sun.schedule.interval_days
        );

        // Winter: the outdoor plant rests, the room keeps its cycle.
        let winter = Utc.with_ymd_and_hms(2026, 1, 15, 12, 0, 0).unwrap();
        let inside = store
            .set_plant_profile(
                indoor.id,
                profile(PlantLocation::Indoor, LightLevel::Indirect, false),
                false,
                winter,
            )
            .unwrap();
        let outside = store
            .set_plant_profile(
                outdoor.id,
                profile(PlantLocation::OutdoorYearRound, LightLevel::Direct, false),
                false,
                winter,
            )
            .unwrap();
        // Winter rest (×2.20) outweighs the sun factor (×0.90 → ~1.98×).
        assert!(
            outside.schedule.interval_days > inside.schedule.interval_days * 3 / 2,
            "winter rest must clearly stretch the outdoor interval ({} vs. {} days)",
            outside.schedule.interval_days,
            inside.schedule.interval_days
        );

        // A heated room dries out faster in winter than an unheated one.
        let heated = store
            .set_plant_profile(
                indoor.id,
                profile(PlantLocation::Indoor, LightLevel::Indirect, true),
                false,
                winter,
            )
            .unwrap();
        assert!(
            heated.schedule.interval_days < inside.schedule.interval_days,
            "heated winter {} days vs. unheated {} days",
            heated.schedule.interval_days,
            inside.schedule.interval_days
        );

        // Outdoor light changes evaporation: shade keeps the pot wet longer.
        let shade = store
            .set_plant_profile(
                outdoor.id,
                profile(PlantLocation::OutdoorYearRound, LightLevel::Low, false),
                false,
                summer,
            )
            .unwrap();
        assert!(
            shade.schedule.interval_days > sun.schedule.interval_days,
            "shade {} days vs. full sun {} days",
            shade.schedule.interval_days,
            sun.schedule.interval_days
        );

        // A/C is a room property: outdoors it is ignored. Heating is only for
        // plants that come inside in winter.
        let balcony = store
            .set_plant_profile(
                outdoor.id,
                profile(PlantLocation::OutdoorYearRound, LightLevel::Direct, true),
                true,
                summer,
            )
            .unwrap();
        assert!(
            !balcony.air_conditioned,
            "outdoor plants cannot be air-conditioned"
        );
        assert!(
            !balcony.heated_in_winter,
            "year-round outdoor plants are never heated in winter"
        );

        // Switching back to indoor restores the indoor profile.
        let back = store
            .set_plant_profile(
                outdoor.id,
                profile(PlantLocation::Indoor, LightLevel::Direct, false),
                false,
                summer,
            )
            .unwrap();
        assert_eq!(back.location, PlantLocation::Indoor);
        let expected = crate::catalog::season_multiplier_for(
            care,
            crate::model::Season::Summer,
            profile(PlantLocation::Indoor, LightLevel::Direct, false),
        );
        assert!((back.schedule.seasonal_factors[1].interval_multiplier - expected).abs() < 1e-9);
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

    // Local calendar time, matching what the phone shows.
    fn local(day: u32, hour: u32) -> DateTime<Utc> {
        use chrono::TimeZone;
        chrono::Local
            .with_ymd_and_hms(2026, 7, day, hour, 0, 0)
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn afternoon_watering_is_due_for_the_morning_reminder() {
        let store = Store::in_memory().unwrap();
        let p = plant("Basilikum", 3);
        store.upsert_plant(&p).unwrap();
        let mut event = WateringEvent::new(p.id, 200);
        event.occurred_at = local(1, 15);
        event.created_at = event.occurred_at;
        store.add_event(&event).unwrap();

        assert!(store.due(local(3, 23)).unwrap().is_empty());
        // The reminder runs at 09:00, six hours before the watering time.
        let due = store.due(local(4, 9)).unwrap();
        assert_eq!(due.len(), 1, "due for the whole third day");
        assert_eq!(due[0].days_overdue, 0);
        // Not overdue on the due day itself, no matter how late it is.
        assert_eq!(store.due(local(4, 23)).unwrap()[0].days_overdue, 0);
        assert_eq!(store.due(local(5, 1)).unwrap()[0].days_overdue, 1);
    }

    #[test]
    fn special_care_and_fertilizing_follow_calendar_days() {
        let store = Store::in_memory().unwrap();
        let mut p = plant("Ficus", 30);
        p.fertilizer_interval_days = Some(5);
        p.special_care_tasks.push(SpecialCareTask::new(
            "rotate",
            SpecialCareKind::Rotating,
            5,
            Vec::new(),
        ));
        store.upsert_plant(&p).unwrap();
        for fertilized in [true, false] {
            let mut event = WateringEvent::new(p.id, 0);
            event.occurred_at = local(1, 15);
            event.created_at = event.occurred_at;
            event.fertilized = fertilized;
            if !fertilized {
                event.special_care_task_id = Some("rotate".to_string());
                event.special_care_kind = Some(SpecialCareKind::Rotating);
            }
            store.add_event(&event).unwrap();
        }
        assert!(store.fertilizer_due(local(5, 23)).unwrap().is_empty());
        assert_eq!(store.fertilizer_due(local(6, 9)).unwrap().len(), 1);
        let rotating = |now| {
            store
                .special_care_due(now)
                .unwrap()
                .into_iter()
                .any(|item| item.task_id == "rotate")
        };
        assert!(!rotating(local(5, 23)));
        assert!(rotating(local(6, 9)));
    }

    #[test]
    fn snooze_and_care_pause_end_at_local_midnight() {
        let store = Store::in_memory().unwrap();
        let p = plant("Farn", 7);
        store.upsert_plant(&p).unwrap();
        // Just after local midnight the UTC date can still be yesterday.
        let snoozed = store.snooze(p.id, 1, local(2, 0)).unwrap();
        assert_eq!(snoozed.snoozed_until, NaiveDate::from_ymd_opt(2026, 7, 3));
        assert!(store.due(local(2, 23)).unwrap().is_empty());
        assert_eq!(store.due(local(3, 0)).unwrap().len(), 1);

        let until = NaiveDate::from_ymd_opt(2026, 7, 10).unwrap();
        store.set_care_pause_until(Some(until)).unwrap();
        assert!(store.active_care_pause(local(9, 23)).unwrap().is_some());
        assert!(store.active_care_pause(local(10, 0)).unwrap().is_none());
    }

    #[test]
    fn snooze_moves_the_due_date_without_counting_as_watering() {
        let store = Store::in_memory().unwrap();
        let mut p = plant("Monstera", 7);
        p.schedule.base_interval_days = Some(7);
        store.upsert_plant(&p).unwrap();
        let now = Utc::now();
        assert_eq!(store.due(now).unwrap().len(), 1, "never watered = due now");

        let snoozed = store.snooze(p.id, 3, now).unwrap();
        assert_eq!(
            snoozed.snoozed_until,
            Some(calendar::local_date(now) + Duration::days(3))
        );
        assert!(
            store.due(now).unwrap().is_empty(),
            "a snoozed plant is no longer due"
        );
        assert!(store.due(now + Duration::days(2)).unwrap().is_empty());
        assert_eq!(
            store.due(now + Duration::days(3)).unwrap().len(),
            1,
            "the plant is due again after the snooze"
        );
        assert!(
            store.last_watered(p.id).unwrap().is_none(),
            "snoozing must not record a watering"
        );

        // A real watering clears the snooze and starts the cycle over.
        store.add_event(&WateringEvent::new(p.id, 300)).unwrap();
        store.clear_snooze(p.id).unwrap();
        assert!(store
            .plant(p.id)
            .unwrap()
            .expect("plant exists")
            .snoozed_until
            .is_none());
        assert!(store.due(now).unwrap().is_empty());

        // The store keeps the documented 1-10 day window.
        let clamped = store.snooze(p.id, 99, now).unwrap();
        assert_eq!(
            clamped.snoozed_until,
            Some(calendar::local_date(now) + Duration::days(10))
        );
        let at_least_one = store.snooze(p.id, 0, now).unwrap();
        assert_eq!(
            at_least_one.snoozed_until,
            Some(calendar::local_date(now) + Duration::days(1))
        );
    }

    #[test]
    fn detected_trend_suggests_adjusting_the_interval() {
        use chrono::TimeZone;
        let store = Store::in_memory().unwrap();
        let mut p = plant("Monstera", 7);
        p.schedule.base_interval_days = Some(7);
        store.upsert_plant(&p).unwrap();

        let start = Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap();
        // Four waterings, 9 days apart -> three late gaps of +2.
        for i in 0..4 {
            let mut event = WateringEvent::new(p.id, 300);
            event.occurred_at = start + Duration::days(i * 9);
            store.add_event(&event).unwrap();
        }
        // A fertilizing event is no watering and must not create a gap.
        let mut fed = WateringEvent::new(p.id, 0);
        fed.fertilized = true;
        fed.occurred_at = start + Duration::days(5);
        store.add_event(&fed).unwrap();

        let trend = store.interval_trend(p.id).unwrap().expect("trend");
        assert_eq!(trend.direction, crate::trend::TrendDirection::Later);
        assert_eq!(trend.consecutive, 3);
        assert_eq!(trend.rounded_deviation, 2);
        assert_eq!(trend.current_base_days, 7);
        assert_eq!(trend.suggested_base_days, 9);

        // With only two waterings there is nothing to conclude yet.
        let young = plant("Farn", 7);
        store.upsert_plant(&young).unwrap();
        let mut first = WateringEvent::new(young.id, 200);
        first.occurred_at = start;
        store.add_event(&first).unwrap();
        assert!(store.interval_trend(young.id).unwrap().is_none());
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
        let total = crate::catalog::CATALOG.len();
        let path =
            std::env::temp_dir().join(format!("water-me-reseed-{}.db", uuid::Uuid::new_v4()));
        {
            let store = Store::open(&path).unwrap();
            assert_eq!(store.species().unwrap().len(), total);
            // Simulate a database created with an older catalogue.
            store.set_meta("catalog_version", "8").unwrap();
            store
                .conn
                .execute("DELETE FROM species WHERE key = 'calathea'", [])
                .unwrap();
            assert_eq!(store.species().unwrap().len(), total - 1);
        }
        {
            let reopened = Store::open(&path).unwrap();
            assert_eq!(
                reopened.species().unwrap().len(),
                total,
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
    fn fertilizing_does_not_reset_the_watering_cycle() {
        let store = Store::in_memory().unwrap();
        let p = plant("Monstera", 7);
        store.upsert_plant(&p).unwrap();

        let mut water = WateringEvent::new(p.id, 250);
        water.occurred_at = Utc::now() - Duration::days(1);
        store.add_event(&water).unwrap();

        let mut feed = WateringEvent::new(p.id, 0);
        feed.fertilized = true;
        store.add_event(&feed).unwrap();

        assert_eq!(
            store.last_watered(p.id).unwrap(),
            Some(water.occurred_at),
            "a fertilizing-only event must not count as watering"
        );
        assert!(store.last_fertilized(p.id).unwrap().is_some());
    }

    #[test]
    fn due_respects_the_configured_hemisphere() {
        let store = Store::in_memory().unwrap();
        let mut p = plant("Monstera", 10);
        p.schedule.base_interval_days = Some(10);
        p.schedule.seasonal_factors = vec![
            crate::model::SeasonalFactor {
                season: crate::model::Season::Spring,
                interval_multiplier: 0.75,
            },
            crate::model::SeasonalFactor {
                season: crate::model::Season::Summer,
                interval_multiplier: 0.5,
            },
            crate::model::SeasonalFactor {
                season: crate::model::Season::Autumn,
                interval_multiplier: 1.5,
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
    fn country_change_and_month_change_recalculate_schedules() {
        let store = Store::in_memory().unwrap();
        let care = crate::catalog::find("monstera").unwrap();
        let mut p = plant("Monstera", care.watering_interval_days);
        p.species_key = Some("monstera".to_string());
        p.schedule.base_interval_days = Some(care.watering_interval_days);
        p.schedule.seasonal_factors = crate::catalog::full_seasonal_factors(care);
        store.upsert_plant(&p).unwrap();

        let january = chrono::DateTime::parse_from_rfc3339("2026-01-15T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let july = chrono::DateTime::parse_from_rfc3339("2026-07-15T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let mut settings = store.settings().unwrap();

        settings.country = Some("DE".to_string());
        store.set_settings(&settings).unwrap();
        assert!(store.refresh_schedules(january).unwrap() >= 1);
        let de_winter = store.plants(false).unwrap()[0].schedule.interval_days;
        store.refresh_schedules(july).unwrap();
        let de_summer = store.plants(false).unwrap()[0].schedule.interval_days;
        assert!(de_summer < de_winter, "month change changes the interval");

        // Back to northern winter before switching hemispheres (DE July and
        // AU January happen to produce the same summer value).
        store.refresh_schedules(january).unwrap();
        settings.country = Some("AU".to_string());
        store.set_settings(&settings).unwrap();
        let changed = store.refresh_schedules(january).unwrap();
        assert_eq!(changed, 1, "country change must recalculate the plant");
        let au_january = store.plants(false).unwrap()[0].schedule.interval_days;
        assert!(
            au_january < de_winter,
            "same month, opposite hemisphere -> different interval"
        );
    }

    #[test]
    fn migration_v2_backfills_profiles_for_legacy_plants() {
        let path = std::env::temp_dir().join(format!("water-me-v2-{}.db", uuid::Uuid::new_v4()));
        {
            let store = Store::open(&path).unwrap();
            let mut legacy = plant("Bogenhanf", 21);
            legacy.species_key = Some("sansevieria".to_string());
            legacy.schedule.base_interval_days = None;
            store.upsert_plant(&legacy).unwrap();
            // Simulate a v1 database.
            store.set_meta("schema_version", "1").unwrap();
        }
        {
            let reopened = Store::open(&path).unwrap();
            assert_eq!(reopened.schema_version(), SCHEMA_VERSION);
            let mut all = reopened.plants(false).unwrap();
            let p = all.remove(0);
            assert!(p.schedule.base_interval_days.is_some());
            assert_eq!(p.schedule.seasonal_factors.len(), 4);
        }
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn migration_v4_seeds_light_and_enforces_outdoor_invariants() {
        use crate::model::{LightLevel, PlantLocation};
        let path = std::env::temp_dir().join(format!("water-me-v4-{}.db", uuid::Uuid::new_v4()));
        {
            let store = Store::open(&path).unwrap();
            let mut legacy = plant("Bogenhanf", 21);
            legacy.species_key = Some("sansevieria".to_string());
            legacy.schedule.base_interval_days = Some(21);
            legacy.location = PlantLocation::OutdoorYearRound;
            legacy.air_conditioned = true;
            legacy.heated_in_winter = true;
            store.upsert_plant(&legacy).unwrap();
            // Simulate a v3 database.
            store.set_meta("schema_version", "3").unwrap();
        }
        {
            let reopened = Store::open(&path).unwrap();
            assert_eq!(reopened.schema_version(), SCHEMA_VERSION);
            let mut all = reopened.plants(false).unwrap();
            let p = all.remove(0);
            assert_eq!(p.light, LightLevel::Low, "light is seeded from the species");
            assert!(
                !p.heated_in_winter,
                "year-round outdoor plants are never heated in winter"
            );
            assert!(!p.air_conditioned);
            let care = crate::catalog::find("sansevieria").unwrap();
            let expected = crate::catalog::seasonal_factors_for(
                care,
                crate::catalog::PlantClimate::new(
                    PlantLocation::OutdoorYearRound,
                    LightLevel::Low,
                    false,
                ),
            );
            assert_eq!(p.schedule.seasonal_factors.len(), 4);
            assert!(
                (p.schedule.seasonal_factors[1].interval_multiplier
                    - expected[1].interval_multiplier)
                    .abs()
                    < 1e-9
            );
        }
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn find_plant_accepts_uuid_and_name() {
        let store = Store::in_memory().unwrap();
        let p = plant("Efeutute", 7);
        store.upsert_plant(&p).unwrap();
        assert_eq!(store.find_plant(&p.id.to_string()).unwrap().len(), 1);
        assert_eq!(store.find_plant("efeut").unwrap().len(), 1);
    }

    #[test]
    fn care_pause_hides_due_until_return_day_and_keeps_plants_untouched() {
        use chrono::TimeZone;
        let store = Store::in_memory().unwrap();
        let mut p = plant("Monstera", 7);
        p.fertilizer_interval_days = Some(14);
        p.schedule.amount_ml = 300;
        store.upsert_plant(&p).unwrap();
        // Never watered/fertilized -> due immediately.
        let now = Utc.with_ymd_and_hms(2026, 7, 1, 10, 0, 0).unwrap();
        assert_eq!(store.due(now).unwrap().len(), 1);
        assert_eq!(store.fertilizer_due(now).unwrap().len(), 1);
        let updated_before = store.plant(p.id).unwrap().unwrap().updated_at;

        let return_day = NaiveDate::from_ymd_opt(2026, 7, 10).unwrap();
        store.set_care_pause_until(Some(return_day)).unwrap();
        assert_eq!(store.active_care_pause(now).unwrap(), Some(return_day));
        assert!(store.due(now).unwrap().is_empty());
        assert!(store.fertilizer_due(now).unwrap().is_empty());
        assert_eq!(
            store.plant(p.id).unwrap().unwrap().updated_at,
            updated_before,
            "pausing care must not touch plants"
        );

        // On the return day the pause is over and the plant is due again.
        let return_morning = return_day.and_hms_opt(8, 0, 0).unwrap().and_utc();
        assert_eq!(store.active_care_pause(return_morning).unwrap(), None);
        assert_eq!(store.due(return_morning).unwrap().len(), 1);
        assert_eq!(store.fertilizer_due(return_morning).unwrap().len(), 1);

        // Clearing ends the pause immediately.
        store.set_care_pause_until(Some(return_day)).unwrap();
        store.set_care_pause_until(None).unwrap();
        assert_eq!(store.due(now).unwrap().len(), 1);
    }

    #[test]
    fn special_care_cycles_complete_snooze_and_custom_tasks() {
        let store = Store::in_memory().unwrap();
        let care = crate::catalog::find("monstera").unwrap();
        let mut p = plant("Monstera", 7);
        p.species_key = Some("monstera".to_string());
        p.schedule.base_interval_days = Some(7);
        p.schedule.seasonal_factors = crate::catalog::full_seasonal_factors(care);
        p.fertilizer_interval_days = Some(14);
        p.special_care_tasks = crate::catalog::default_special_care_tasks(care);
        assert!(!p.special_care_tasks.is_empty());
        store.upsert_plant(&p).unwrap();

        let now = Utc::now();
        let mut water = WateringEvent::new(p.id, 250);
        water.occurred_at = now - Duration::days(1);
        store.add_event(&water).unwrap();
        let mut feed = WateringEvent::new(p.id, 0);
        feed.fertilized = true;
        feed.occurred_at = now;
        store.add_event(&feed).unwrap();

        // Extra tasks were never done -> due; fertilizing is 14 days away.
        let due = store.special_care_due(now).unwrap();
        assert_eq!(due.len(), p.special_care_tasks.len());
        assert!(due
            .iter()
            .all(|item| item.kind != SpecialCareKind::Fertilize));

        // Completing a task records an append-only special-care event and
        // does not disturb the watering/fertilizing cycles.
        let first = due[0].clone();
        let event = store
            .complete_special_care(p.id, &first.task_id, "done")
            .unwrap();
        assert_eq!(
            event.special_care_task_id.as_deref(),
            Some(first.task_id.as_str())
        );
        assert_eq!(event.special_care_kind, Some(first.kind));
        assert!(!event.fertilized);
        assert!(!event.is_watering());
        assert_eq!(store.last_watered(p.id).unwrap(), Some(water.occurred_at));
        let due_after = store.special_care_due(now).unwrap();
        assert_eq!(due_after.len(), due.len() - 1);
        assert!(due_after.iter().all(|item| item.task_id != first.task_id));

        // Snooze moves one task without completing it.
        let second = due_after[0].clone();
        store
            .snooze_special_care(p.id, &second.task_id, 3, now)
            .unwrap();
        assert!(store
            .special_care_due(now)
            .unwrap()
            .iter()
            .all(|item| item.task_id != second.task_id));
        assert!(store
            .special_care_due(now + Duration::days(4))
            .unwrap()
            .iter()
            .any(|item| item.task_id == second.task_id));
        // Completing clears the snooze again.
        store
            .complete_special_care(p.id, &second.task_id, "")
            .unwrap();
        let plant_after = store.plant(p.id).unwrap().unwrap();
        let task = plant_after
            .special_care_tasks
            .iter()
            .find(|task| task.id == second.task_id)
            .unwrap();
        assert!(task.snoozed_until.is_none());

        // Custom task add/update/disable/remove.
        let updated = store
            .add_special_care_task(
                p.id,
                SpecialCareKind::Custom,
                "Staub wischen",
                5,
                "Regal abwischen",
            )
            .unwrap();
        let custom = updated
            .special_care_tasks
            .iter()
            .find(|task| task.kind == SpecialCareKind::Custom)
            .unwrap()
            .clone();
        assert!(store
            .special_care_due(now)
            .unwrap()
            .iter()
            .any(|item| item.task_id == custom.id));
        store
            .update_special_care_task(p.id, &custom.id, "Blätter putzen", 9, "Mit Tuch", false)
            .unwrap();
        let updated = store.plant(p.id).unwrap().unwrap();
        let custom = updated
            .special_care_tasks
            .iter()
            .find(|task| task.id == custom.id)
            .unwrap();
        assert_eq!(custom.name, "Blätter putzen");
        assert_eq!(custom.interval_days, 9);
        assert!(!custom.enabled);
        assert!(store
            .special_care_due(now)
            .unwrap()
            .iter()
            .all(|item| item.task_id != custom.id));
        let removed = store.remove_special_care_task(p.id, &custom.id).unwrap();
        assert!(removed
            .special_care_tasks
            .iter()
            .all(|task| task.id != custom.id));
        // History stays append-only after removing the definition.
        assert!(store
            .events(Some(p.id), 100)
            .unwrap()
            .iter()
            .any(|event| event.special_care_task_id.as_deref() == Some(first.task_id.as_str())));

        // A care pause hides all Special Care tasks without touching them.
        store
            .set_care_pause_until(Some(calendar::local_date(now) + Duration::days(2)))
            .unwrap();
        assert!(store.special_care_due(now).unwrap().is_empty());
        store.set_care_pause_until(None).unwrap();

        // Watering-only switch hides every special-care task (and the
        // fertilizing cycle) while keeping the stored tasks.
        let mut hungry = plant("Hungrig", 7);
        hungry.fertilizer_interval_days = Some(14);
        store.upsert_plant(&hungry).unwrap();
        assert_eq!(store.fertilizer_due(now).unwrap().len(), 1);
        store.set_special_care_enabled(false).unwrap();
        assert!(store.special_care_due(now).unwrap().is_empty());
        assert!(store.fertilizer_due(now).unwrap().is_empty());
        let stored = store.plant(p.id).unwrap().unwrap();
        assert!(!stored.special_care_tasks.is_empty());
        store.set_special_care_enabled(true).unwrap();

        // The fertilizing cycle appears as the stable "fertilize" task and
        // respects its own snooze.
        let due = store.special_care_due(now).unwrap();
        assert!(due
            .iter()
            .any(|item| item.plant_id == hungry.id && item.kind == SpecialCareKind::Fertilize));
        store
            .snooze_special_care(hungry.id, FERTILIZE_TASK_ID, 3, now)
            .unwrap();
        assert!(store.fertilizer_due(now).unwrap().is_empty());
        assert!(store
            .special_care_due(now)
            .unwrap()
            .iter()
            .all(|item| !(item.plant_id == hungry.id && item.kind == SpecialCareKind::Fertilize)));
        store
            .complete_special_care(hungry.id, FERTILIZE_TASK_ID, "")
            .unwrap();
        let fed = store.plant(hungry.id).unwrap().unwrap();
        assert!(fed.fertilizer_snoozed_until.is_none());
        assert!(store.last_fertilized(hungry.id).unwrap().is_some());
    }

    #[test]
    fn migration_v5_seeds_special_care_tasks_without_touching_plant() {
        use chrono::TimeZone;
        let path = std::env::temp_dir().join(format!("water-me-v5-{}.db", uuid::Uuid::new_v4()));
        let fixed_updated = Utc.with_ymd_and_hms(2025, 5, 1, 8, 0, 0).unwrap();
        {
            let store = Store::open(&path).unwrap();
            let mut legacy = plant("Bogenhanf", 21);
            legacy.species_key = Some("sansevieria".to_string());
            legacy.schedule.base_interval_days = Some(21);
            legacy.updated_at = fixed_updated;
            store.upsert_plant(&legacy).unwrap();
            // Simulate a v4 database.
            store.set_meta("schema_version", "4").unwrap();
        }
        {
            let reopened = Store::open(&path).unwrap();
            assert_eq!(reopened.schema_version(), SCHEMA_VERSION);
            let p = reopened.plants(false).unwrap().remove(0);
            assert_eq!(
                p.updated_at, fixed_updated,
                "seeding catalogue tasks is derived data, not a user edit"
            );
            assert!(!p.special_care_tasks.is_empty());
            assert!(p
                .special_care_tasks
                .iter()
                .all(|task| task.id.starts_with("default:")));
            let events = reopened.events(Some(p.id), 100).unwrap();
            assert_eq!(events.len(), p.special_care_tasks.len());
            assert!(events
                .iter()
                .all(|event| event.special_care_task_id.is_some() && !event.is_watering()));
            assert!(reopened.last_watered(p.id).unwrap().is_none());
        }
        {
            // Reopening is idempotent: the v5 step does not run twice.
            let reopened = Store::open(&path).unwrap();
            let p = reopened.plants(false).unwrap().remove(0);
            assert_eq!(
                reopened.events(Some(p.id), 100).unwrap().len(),
                p.special_care_tasks.len()
            );
        }
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn migration_v8_repairs_missing_special_care_baselines() {
        use chrono::TimeZone;
        let path = std::env::temp_dir().join(format!("water-me-v8-{}.db", uuid::Uuid::new_v4()));
        let fixed_updated = Utc.with_ymd_and_hms(2025, 5, 1, 8, 0, 0).unwrap();
        let care = crate::catalog::find("monstera").unwrap();
        {
            let store = Store::open(&path).unwrap();
            let mut legacy = plant("Monstera", 7);
            legacy.updated_at = fixed_updated;
            legacy.special_care_tasks = crate::catalog::default_special_care_tasks(care);
            legacy
                .special_care_tasks
                .push(crate::model::SpecialCareTask::new(
                    "custom-1",
                    SpecialCareKind::Custom,
                    14,
                    Vec::new(),
                ));
            legacy.fertilizer_interval_days = Some(14);
            store.upsert_plant(&legacy).unwrap();
            // Simulate a v7 database whose plant JSON has tasks but no seeded
            // completion events (as after a broken sync/import).
            store.set_meta("schema_version", "7").unwrap();
        }
        {
            let reopened = Store::open(&path).unwrap();
            assert_eq!(reopened.schema_version(), SCHEMA_VERSION);
            let p = reopened.plants(false).unwrap().remove(0);
            assert_eq!(p.updated_at, fixed_updated);
            let events = reopened.events(Some(p.id), 100).unwrap();
            let default_tasks = p
                .special_care_tasks
                .iter()
                .filter(|task| task.id.starts_with("default:"))
                .count();
            assert_eq!(events.len(), default_tasks + 1);
            assert!(events.iter().all(|event| event.seeded));
            assert!(events.iter().any(|event| event.fertilized));
            assert!(events
                .iter()
                .all(|event| event.special_care_task_id.as_deref() != Some("custom-1")));
            // Idempotent: the repair adds nothing on a second run.
            assert_eq!(
                reopened.repair_missing_care_baselines(Utc::now()).unwrap(),
                0
            );
            let now = Utc::now();
            let due = reopened.special_care_due(now).unwrap();
            assert_eq!(due.len(), 1);
            assert_eq!(due[0].task_id, "custom-1");
        }
        std::fs::remove_file(path).ok();
    }
}
