use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub type PlantId = Uuid;
pub type EventId = Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LightLevel {
    Low,
    #[default]
    Indirect,
    Bright,
    Direct,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    /// Northern-hemisphere meteorological seasons, by month number (1-12).
    pub fn for_month(month: u32) -> Self {
        match month {
            3..=5 => Season::Spring,
            6..=8 => Season::Summer,
            9..=11 => Season::Autumn,
            _ => Season::Winter,
        }
    }

    /// Season in the given hemisphere (southern seasons are shifted by 6 months).
    pub fn for_month_in(month: u32, hemisphere: crate::catalog::Hemisphere) -> Self {
        let shifted = match hemisphere {
            crate::catalog::Hemisphere::North => month,
            crate::catalog::Hemisphere::South => ((month + 5) % 12) + 1,
        };
        Self::for_month(shifted)
    }
}

/// Optional per-season adjustment to the base watering interval.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeasonalFactor {
    pub season: Season,
    /// e.g. `0.7` means water more often in that season.
    pub interval_multiplier: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WateringSchedule {
    /// Effective interval for the current country + month (recalculated).
    pub interval_days: u32,
    /// Stable, user/species-chosen base. `None` for legacy plants without a
    /// seasonal profile: they keep their flat interval.
    #[serde(default)]
    pub base_interval_days: Option<u32>,
    pub amount_ml: u32,
    /// Preferred local wall-clock time for reminders, `"HH:MM"`.
    pub preferred_time: String,
    pub seasonal_factors: Vec<SeasonalFactor>,
    pub reminder_enabled: bool,
}

impl Default for WateringSchedule {
    fn default() -> Self {
        Self {
            interval_days: 7,
            base_interval_days: None,
            amount_ml: 250,
            preferred_time: "08:00".to_string(),
            seasonal_factors: Vec::new(),
            reminder_enabled: true,
        }
    }
}

impl WateringSchedule {
    pub fn effective_interval_days(&self, month: u32) -> u32 {
        self.effective_interval_days_in(month, crate::catalog::Hemisphere::North)
    }

    /// Season-aware interval for the given hemisphere.
    pub fn effective_interval_days_in(
        &self,
        month: u32,
        hemisphere: crate::catalog::Hemisphere,
    ) -> u32 {
        let season = Season::for_month_in(month, hemisphere);
        let factor = self
            .seasonal_factors
            .iter()
            .find(|f| f.season == season)
            .map(|f| f.interval_multiplier)
            .unwrap_or(1.0);
        (self.interval_days as f64 * factor).round().max(1.0) as u32
    }

    /// A plant that has never been watered is due immediately.
    pub fn next_due(&self, last: Option<DateTime<Utc>>, now: DateTime<Utc>) -> DateTime<Utc> {
        self.next_due_in(last, now, crate::catalog::Hemisphere::North)
    }

    pub fn next_due_in(
        &self,
        last: Option<DateTime<Utc>>,
        now: DateTime<Utc>,
        hemisphere: crate::catalog::Hemisphere,
    ) -> DateTime<Utc> {
        match last {
            Some(t) => {
                t + Duration::days(i64::from(
                    self.effective_interval_days_in(now.month(), hemisphere),
                ))
            }
            None => now,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WateringMethod {
    #[default]
    Top,
    Bottom,
    Soak,
    Spray,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventSource {
    #[default]
    Manual,
    Sync,
    Import,
    Reminder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnitSystem {
    #[default]
    Metric,
    Imperial,
}

/// A plant, including its care metadata. `data` lives as JSON in SQLite so the
/// model can evolve without heavyweight column migrations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plant {
    pub id: PlantId,
    pub name: String,
    /// Link into the built-in/extended species catalogue.
    pub species_key: Option<String>,
    pub species_display: String,
    pub room: String,
    pub pot_size_cm: Option<u32>,
    pub soil: Option<String>,
    pub light: LightLevel,
    pub notes: String,
    pub tags: Vec<String>,
    pub photo_path: Option<String>,
    pub acquired_on: Option<NaiveDate>,
    pub schedule: WateringSchedule,
    /// `None` = kein Duenge-Rhythmus hinterlegt.
    #[serde(default)]
    pub fertilizer_interval_days: Option<u32>,
    /// Vorausgefuellte Pflegehinweise (aus dem Arten-Katalog, editierbar).
    #[serde(default)]
    pub care_notes: String,
    #[serde(default)]
    pub water_quality: crate::catalog::WaterQuality,
    /// Explizites Verschieben ("Snooze"): die nächste Fälligkeit liegt nicht
    /// vor diesem Datum, ohne als Gießen zu zählen. Wird beim Gießen gelöscht.
    #[serde(default)]
    pub snoozed_until: Option<NaiveDate>,
    /// Basisintervall, das der Nutzer als Trend-Vorschlag ("du gießt
    /// konstant später") abgelehnt hat. Verhindert, dass dasselbe Pop-up
    /// wiederholt erscheint; ein anderer Vorschlag fragt trotzdem.
    #[serde(default)]
    pub trend_dismissed_days: Option<u32>,
    /// Waterings before this instant are already reflected in the current
    /// interval (set when a trend suggestion was accepted), so they must not
    /// trigger the opposite suggestion right away.
    #[serde(default)]
    pub trend_baseline_at: Option<DateTime<Utc>>,
    pub archived: bool,
    pub created_at: DateTime<Utc>,
    /// Last logical modification; used for last-write-wins conflict resolution.
    pub updated_at: DateTime<Utc>,
}

impl Plant {
    pub fn new(name: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            species_key: None,
            species_display: String::new(),
            room: String::new(),
            pot_size_cm: None,
            soil: None,
            light: LightLevel::default(),
            notes: String::new(),
            tags: Vec::new(),
            photo_path: None,
            acquired_on: None,
            schedule: WateringSchedule::default(),
            fertilizer_interval_days: None,
            care_notes: String::new(),
            water_quality: crate::catalog::WaterQuality::default(),
            snoozed_until: None,
            trend_dismissed_days: None,
            trend_baseline_at: None,
            archived: false,
            created_at: now,
            updated_at: now,
        }
    }

    /// Call after any field change so sync can detect the edit.
    pub fn touch(&mut self) {
        self.updated_at = Utc::now();
    }

    /// Next watering date: last watering plus the effective (climate-adjusted)
    /// interval, but never earlier than an explicit snooze. Plants without any
    /// watering are due immediately. `snoozed_until` only moves the date into
    /// the future — it is not a watering, so `last_watered` stays untouched.
    pub fn due_at(
        &self,
        last_watered: Option<DateTime<Utc>>,
        effective_days: u32,
        now: DateTime<Utc>,
    ) -> DateTime<Utc> {
        let base = last_watered
            .map(|t| t + Duration::days(i64::from(effective_days)))
            .unwrap_or(now);
        match self.snoozed_until {
            Some(date) => base.max(date.and_time(chrono::NaiveTime::MIN).and_utc()),
            None => base,
        }
    }
}

/// Append-only history record. Events are de-duplicated by `id` during merge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WateringEvent {
    pub id: EventId,
    pub plant_id: PlantId,
    pub occurred_at: DateTime<Utc>,
    pub amount_ml: u32,
    pub method: WateringMethod,
    pub fertilized: bool,
    pub notes: String,
    pub source: EventSource,
    pub created_at: DateTime<Utc>,
}

impl WateringEvent {
    pub fn new(plant_id: PlantId, amount_ml: u32) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            plant_id,
            occurred_at: now,
            amount_ml,
            method: WateringMethod::default(),
            fertilized: false,
            notes: String::new(),
            source: EventSource::Manual,
            created_at: now,
        }
    }
}

/// A care preset. `builtin` entries ship with the app; users can add their own.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeciesProfile {
    pub key: String,
    pub display_name: String,
    pub botanical_name: Option<String>,
    pub water_notes: String,
    pub light: LightLevel,
    pub default_schedule: WateringSchedule,
    pub builtin: bool,
    pub updated_at: DateTime<Utc>,
}

/// Device-local settings. Deliberately excluded from backups.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub device_id: String,
    pub unit: UnitSystem,
    pub local_backup_dir: Option<String>,
    pub preferred_provider: Option<String>,
    pub last_sync_at: Option<DateTime<Utc>>,
    /// ISO 3166-1 alpha-2, aus der Geraete-Locale (kein GPS noetig).
    #[serde(default)]
    pub country: Option<String>,
    /// Klimatisierter Raum: Hitze verkuerzt das Intervall nicht, nur das
    /// lichtgetriebene Saisonprofil bleibt wirksam.
    #[serde(default)]
    pub air_conditioned: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            device_id: Uuid::new_v4().to_string(),
            unit: UnitSystem::default(),
            local_backup_dir: None,
            preferred_provider: Some("local".to_string()),
            last_sync_at: None,
            country: None,
            air_conditioned: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuePlant {
    pub plant: Plant,
    pub last_watered_at: Option<DateTime<Utc>>,
    pub due_at: DateTime<Utc>,
    pub days_overdue: i64,
}

/// Seed catalogue. The single source of truth is the researched
/// [`crate::catalog::CATALOG`]; this maps it into the persisted shape.
pub fn builtin_species() -> Vec<SpeciesProfile> {
    let now = Utc::now();
    crate::catalog::CATALOG
        .iter()
        .map(|care| SpeciesProfile {
            key: care.key.to_string(),
            display_name: care.display_name.to_string(),
            botanical_name: Some(care.botanical_name.to_string()),
            water_notes: care.care_notes.to_string(),
            light: care.light,
            default_schedule: WateringSchedule {
                interval_days: care.watering_interval_days,
                base_interval_days: Some(care.watering_interval_days),
                amount_ml: care.amount_ml,
                seasonal_factors: crate::catalog::full_seasonal_factors(care),
                ..WateringSchedule::default()
            },
            builtin: true,
            updated_at: now,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seasonal_factor_shortens_summer_interval() {
        let schedule = WateringSchedule {
            interval_days: 10,
            seasonal_factors: vec![
                SeasonalFactor {
                    season: Season::Summer,
                    interval_multiplier: 0.75,
                },
                SeasonalFactor {
                    season: Season::Winter,
                    interval_multiplier: 1.5,
                },
            ],
            ..WateringSchedule::default()
        };
        assert_eq!(schedule.effective_interval_days(1), 15);
        assert_eq!(schedule.effective_interval_days(7), 8);
        assert_eq!(schedule.effective_interval_days(4), 10);
    }

    #[test]
    fn never_watered_plant_is_due_now() {
        let schedule = WateringSchedule::default();
        let now = Utc::now();
        assert_eq!(schedule.next_due(None, now), now);
    }
}
