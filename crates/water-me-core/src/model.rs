use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub type PlantId = Uuid;
pub type EventId = Uuid;

/// Stable task id used by the scheduling API for the existing fertilizing
/// cycle (which stays configured via `Plant::fertilizer_interval_days` so the
/// watering/fertilizing model does not change).
pub const FERTILIZE_TASK_ID: &str = "fertilize";

fn default_true() -> bool {
    true
}

fn utc_now() -> DateTime<Utc> {
    Utc::now()
}

fn seasonal_multiplier(factors: &[SeasonalFactor], season: Season) -> f64 {
    factors
        .iter()
        .find(|f| f.season == season)
        .map(|f| f.interval_multiplier)
        .unwrap_or(1.0)
}

fn effective_interval_days(
    base: u32,
    factors: &[SeasonalFactor],
    month: u32,
    hemisphere: crate::catalog::Hemisphere,
) -> u32 {
    let season = Season::for_month_in(month, hemisphere);
    (base as f64 * seasonal_multiplier(factors, season))
        .round()
        .max(1.0) as u32
}

/// Non-watering care tasks bundled under the "Special Care" button. The
/// existing fertilizing cycle is represented as `Fertilize` but remains stored
/// in `Plant::fertilizer_interval_days` + `fertilized` events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpecialCareKind {
    Fertilize,
    LeafCleaning,
    Misting,
    Rotating,
    Pruning,
    PestControl,
    Repotting,
    Custom,
}

impl SpecialCareKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fertilize => "fertilize",
            Self::LeafCleaning => "leaf_cleaning",
            Self::Misting => "misting",
            Self::Rotating => "rotating",
            Self::Pruning => "pruning",
            Self::PestControl => "pest_control",
            Self::Repotting => "repotting",
            Self::Custom => "custom",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "fertilize" | "fertilise" | "duengen" | "düngen" | "fertilizing" => {
                Some(Self::Fertilize)
            }
            "leaf_cleaning" | "leaf-cleaning" | "leaves" | "blaetter_abwischen" => {
                Some(Self::LeafCleaning)
            }
            "misting" | "mist" | "spray" | "bespruehen" | "besprühen" => Some(Self::Misting),
            "rotating" | "rotate" | "drehen" => Some(Self::Rotating),
            "pruning" | "prune" | "trim" | "schneiden" | "rueckschnitt" | "rückschnitt" => {
                Some(Self::Pruning)
            }
            "pest_control" | "pest-control" | "pests" | "schaedlinge" | "schädlinge" => {
                Some(Self::PestControl)
            }
            "repotting" | "repot" | "umtopfen" => Some(Self::Repotting),
            "custom" | "eigene" => Some(Self::Custom),
            _ => None,
        }
    }

    pub fn is_builtin(self) -> bool {
        !matches!(self, Self::Custom)
    }
}

/// One recurring care task attached to a plant. The plant owns the definition
/// (so it travels with the plant's LWW row in backups/sync); completions are
/// append-only `WateringEvent`s. Built-in tasks seeded from the catalogue use
/// deterministic ids (`default:<kind>`) so devices migrating the same plant do
/// not create duplicate tasks.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecialCareTask {
    pub id: String,
    pub kind: SpecialCareKind,
    /// User-visible name; required for `Custom`, ignored for built-ins (their
    /// title is localized by kind at display time).
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_care_interval")]
    pub interval_days: u32,
    /// Optional custom instructions. Empty means "use the localized catalogue
    /// default for the kind".
    #[serde(default)]
    pub instructions: String,
    #[serde(default)]
    pub seasonal_factors: Vec<SeasonalFactor>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// "Später erinnern" moves only this task's due date; no completion event.
    #[serde(default)]
    pub snoozed_until: Option<NaiveDate>,
}

fn default_care_interval() -> u32 {
    14
}

impl SpecialCareTask {
    pub fn new(
        id: impl Into<String>,
        kind: SpecialCareKind,
        interval_days: u32,
        seasonal_factors: Vec<SeasonalFactor>,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            name: String::new(),
            interval_days: interval_days.max(1),
            instructions: String::new(),
            seasonal_factors,
            enabled: true,
            snoozed_until: None,
        }
    }

    pub fn default_id(kind: SpecialCareKind) -> String {
        format!("default:{}", kind.as_str())
    }

    pub fn effective_interval_days_in(
        &self,
        month: u32,
        hemisphere: crate::catalog::Hemisphere,
    ) -> u32 {
        effective_interval_days(
            self.interval_days,
            &self.seasonal_factors,
            month,
            hemisphere,
        )
    }

    pub fn effective_interval_days(&self, month: u32) -> u32 {
        self.effective_interval_days_in(month, crate::catalog::Hemisphere::North)
    }

    /// Next due date: last completion plus effective interval, never earlier
    /// than a task-level snooze. Never done = due now.
    pub fn next_due_in(
        &self,
        last_done: Option<DateTime<Utc>>,
        now: DateTime<Utc>,
        hemisphere: crate::catalog::Hemisphere,
    ) -> DateTime<Utc> {
        let interval = self.effective_interval_days_in(now.month(), hemisphere);
        let base = last_done
            .map(|t| t + Duration::days(i64::from(interval)))
            .unwrap_or(now);
        match self.snoozed_until {
            Some(date) => base.max(date.and_time(chrono::NaiveTime::MIN).and_utc()),
            None => base,
        }
    }
}

/// A special-care task whose due date has arrived (or is within the
/// fertilizing lead window). Returned by the store; the FFI adds localized
/// titles/instructions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DueSpecialCare {
    pub plant_id: PlantId,
    pub plant_name: String,
    pub room: String,
    pub species_key: Option<String>,
    pub task_id: String,
    pub kind: SpecialCareKind,
    pub custom_name: String,
    pub stored_instructions: String,
    pub due_at: DateTime<Utc>,
    pub last_done_at: Option<DateTime<Utc>>,
    pub days_overdue: i64,
    pub effective_days: u32,
    pub snoozed_until: Option<NaiveDate>,
}

/// Licht am Standort. Drinnen beschreibt es nur, was die Art braucht; draußen
/// entscheidet es mit, wie schnell der Topf austrocknet (Sonne = mehr
/// Verdunstung, Schatten = weniger). Deshalb gibt es kein zweites Feld
/// „Außenlicht“ — die Pflanze hat genau einen Lichtwert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LightLevel {
    /// Schatten / Nordfenster.
    Low,
    /// Hell ohne pralle Sonne (Standard).
    #[default]
    Indirect,
    /// Halbschatten, Sonne nur zeitweise.
    Bright,
    /// Volle Sonne.
    Direct,
}

impl LightLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Indirect => "indirect",
            Self::Bright => "bright",
            Self::Direct => "direct",
        }
    }

    /// Accepts the JSON keys plus a few German words, so CLI users do not have
    /// to remember the English identifiers.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "low" | "schatten" | "dunkel" => Some(Self::Low),
            "indirect" | "indirekt" | "hell" => Some(Self::Indirect),
            "bright" | "halbschatten" => Some(Self::Bright),
            "direct" | "sonne" | "vollsonne" => Some(Self::Direct),
            _ => None,
        }
    }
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
        let factor = seasonal_multiplier(&self.seasonal_factors, season);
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
/// Wo eine Pflanze steht. Der Standort entscheidet, mit welchem Klimaprofil
/// gerechnet wird: drinnen herrscht ein enges Temperaturband (ca. 19–26 °C),
/// draußen gilt das Landeswetter mit deutlich größerer Winteramplitude.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PlantLocation {
    /// Zimmerpflanze.
    #[default]
    Indoor,
    /// Im Sommer draußen, im Winter drinnen (Balkon, Terrasse, Kübel).
    OutdoorSeasonal,
    /// Ganzjährig draußen (Garten, Beet, Balkon mit Winterharten).
    OutdoorYearRound,
}

impl PlantLocation {
    pub fn as_str(self) -> &'static str {
        match self {
            PlantLocation::Indoor => "indoor",
            PlantLocation::OutdoorSeasonal => "outdoor_seasonal",
            PlantLocation::OutdoorYearRound => "outdoor_year_round",
        }
    }

    /// Parse the value that comes over the FFI (`"indoor"`, ...).
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "indoor" | "drinnen" => Some(PlantLocation::Indoor),
            "outdoor_seasonal" | "outdoor" | "seasonal" | "draussen" => {
                Some(PlantLocation::OutdoorSeasonal)
            }
            "outdoor_year_round" | "year_round" | "ganzjaehrig" => {
                Some(PlantLocation::OutdoorYearRound)
            }
            _ => None,
        }
    }

    /// Steht die Pflanze in diesem Monat überhaupt draußen?
    pub fn is_outdoor(self) -> bool {
        !matches!(self, PlantLocation::Indoor)
    }

    /// Ganzjährig draußen: nur dann ist Frost ein Überlebensrisiko.
    pub fn is_year_round_outdoor(self) -> bool {
        matches!(self, PlantLocation::OutdoorYearRound)
    }
}

fn default_photo_focus() -> f64 {
    0.5
}

/// Pot material: porous terracotta dries faster than non-porous plastic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PotMaterial {
    Terracotta,
    Plastic,
}

impl PotMaterial {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Terracotta => "terracotta",
            Self::Plastic => "plastic",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "terracotta" | "clay" | "ton" | "toepfer" | "töpfer" => Some(Self::Terracotta),
            "plastic" | "kunststoff" | "plastik" => Some(Self::Plastic),
            _ => None,
        }
    }
}

/// Substrate family for watering advice. The concrete mix stays user data;
/// these coarse groups drive the recommendation hints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Substrate {
    /// Peat/coir-heavy standard houseplant mix: holds a lot of water.
    PeatBased,
    /// Loam/mineral/perlite-rich mix: drains faster and holds less.
    Mineral,
    /// Very free-draining cactus/succulent mix.
    Cactus,
    /// Coarse orchid bark: little water retention, needs thorough flushing.
    OrchidBark,
}

impl Substrate {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PeatBased => "peat_based",
            Self::Mineral => "mineral",
            Self::Cactus => "cactus",
            Self::OrchidBark => "orchid_bark",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "peat_based" | "peat-based" | "peat" | "torf" | "torfhaltig" => Some(Self::PeatBased),
            "mineral" | "mineralisch" | "loam" => Some(Self::Mineral),
            "cactus" | "kakteensubstrat" | "cactus_mix" => Some(Self::Cactus),
            "orchid_bark" | "orchid-bark" | "orchid" | "orchideenrinde" | "rinde" => {
                Some(Self::OrchidBark)
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plant {
    pub id: PlantId,
    pub name: String,
    /// Link into the built-in/extended species catalogue.
    pub species_key: Option<String>,
    pub species_display: String,
    pub room: String,
    /// Free-form exact location ("Regal am Ostfenster"). Optional collection
    /// field (#20), hidden in the UI unless `Settings::extra_fields_enabled`.
    #[serde(default)]
    pub location_detail: String,
    /// Optional barcode / inventory code, entered or generated in the app.
    #[serde(default)]
    pub barcode: Option<String>,
    /// Optional purchase price (#20). Stored in the plant JSON and synced.
    #[serde(default)]
    pub price: Option<f64>,
    /// Wo die Pflanze steht: drinnen, nur im Sommer draußen oder ganzjährig
    /// draußen. Bestimmt, welches Klimaprofil (Innenraum vs. Landeswetter)
    /// für die Intervallberechnung gilt.
    #[serde(default)]
    pub location: PlantLocation,
    /// Klimatisierter Raum (nur bei `Indoor` wirksam): die Sommerhitze
    /// verkürzt das Intervall dann nicht.
    #[serde(default)]
    pub air_conditioned: bool,
    /// Im Winter geheizt. Heizungsluft ist trocken, der Topf trocknet schneller
    /// aus als in einem ungeheizten Raum — deshalb ein eigener Haken statt
    /// „Klimaanlage“ (die wirkt im Sommer, die Heizung im Winter). Gilt für
    /// drinnen und für saisonal draußen stehende Pflanzen (die im Winter
    /// drinnen stehen), nie für ganzjährig draußen.
    #[serde(default)]
    pub heated_in_winter: bool,
    pub pot_size_cm: Option<u32>,
    /// Pot height in cm (together with `pot_size_cm` as diameter for the
    /// approximate pot volume used by the watering recommendation).
    #[serde(default)]
    pub pot_height_cm: Option<u32>,
    #[serde(default)]
    pub pot_material: Option<PotMaterial>,
    /// Whether the pot has drainage holes; `None` = not specified (old plants).
    #[serde(default)]
    pub drainage: Option<bool>,
    #[serde(default)]
    pub substrate: Option<Substrate>,
    pub soil: Option<String>,
    pub light: LightLevel,
    pub notes: String,
    pub tags: Vec<String>,
    pub photo_path: Option<String>,
    /// Normalized focal point of the card photo crop (0.0 = top/left,
    /// 1.0 = bottom/right). The list and detail bands align the image to this
    /// point, so dragging the crop preview chooses what stays visible.
    #[serde(default = "default_photo_focus")]
    pub photo_focus_x: f64,
    #[serde(default = "default_photo_focus")]
    pub photo_focus_y: f64,
    /// Additional diary photos besides the profile photo (`photo_path`).
    /// Paths stay device-local; backups and sync only carry the reference.
    #[serde(default)]
    pub diary_photos: Vec<DiaryPhoto>,
    pub acquired_on: Option<NaiveDate>,
    pub schedule: WateringSchedule,
    /// `None` = kein Duenge-Rhythmus hinterlegt.
    #[serde(default)]
    pub fertilizer_interval_days: Option<u32>,
    /// "Später erinnern" for the fertilizing task; like `snoozed_until` for
    /// watering it only moves the date and never records a fertilization.
    #[serde(default)]
    pub fertilizer_snoozed_until: Option<NaiveDate>,
    /// Non-watering, non-fertilizing care tasks (leaf cleaning, misting,
    /// rotating, pruning, pest checks, user-defined custom tasks). Seeded from
    /// the catalogue for new and migrated plants; user-overridable.
    #[serde(default)]
    pub special_care_tasks: Vec<SpecialCareTask>,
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
            location_detail: String::new(),
            barcode: None,
            price: None,
            location: PlantLocation::default(),
            air_conditioned: false,
            heated_in_winter: false,
            pot_size_cm: None,
            pot_height_cm: None,
            pot_material: None,
            drainage: None,
            substrate: None,
            soil: None,
            light: LightLevel::default(),
            notes: String::new(),
            tags: Vec::new(),
            photo_path: None,
            photo_focus_x: default_photo_focus(),
            photo_focus_y: default_photo_focus(),
            diary_photos: Vec::new(),
            acquired_on: None,
            schedule: WateringSchedule::default(),
            fertilizer_interval_days: None,
            fertilizer_snoozed_until: None,
            special_care_tasks: Vec::new(),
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

    /// Whether the plant spends its cold season in a heated room. Only
    /// year-round outdoor plants never do — they stay outside.
    pub fn winter_heating_applies(&self) -> bool {
        self.heated_in_winter && !self.location.is_year_round_outdoor()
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

    /// Next fertilizing date from the existing `fertilizer_interval_days`
    /// cycle, respecting an explicit "remind me later" snooze. `None` when no
    /// fertilizing cycle is configured.
    pub fn fertilizer_due_at(
        &self,
        last_fertilized: Option<DateTime<Utc>>,
        now: DateTime<Utc>,
    ) -> Option<DateTime<Utc>> {
        self.fertilizer_interval_days.map(|days| {
            let base = last_fertilized
                .map(|t| t + Duration::days(i64::from(days)))
                .unwrap_or(now);
            match self.fertilizer_snoozed_until {
                Some(date) => base.max(date.and_time(chrono::NaiveTime::MIN).and_utc()),
                None => base,
            }
        })
    }
}

/// Append-only history record. Events are de-duplicated by `id` during merge.
/// A special-care completion is also such an event: `fertilized` stays false
/// and `special_care_task_id`/`special_care_kind` identify the task, so
/// watering/fertilizing logic keeps working unchanged (and excludes these
/// events wherever it looks for waterings).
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
    #[serde(default)]
    pub special_care_task_id: Option<String>,
    #[serde(default)]
    pub special_care_kind: Option<SpecialCareKind>,
    /// `true` for synthetic baseline events that only anchor a care cycle
    /// (seeded when adding a plant or by the schema-v5 migration, when no
    /// explicit last-watering/last-fertilizing date was given). They keep the
    /// scheduling math working but are not real care actions and therefore do
    /// not appear in the plant diary.
    #[serde(default)]
    pub seeded: bool,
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
            special_care_task_id: None,
            special_care_kind: None,
            seeded: false,
        }
    }

    pub fn is_watering(&self) -> bool {
        !self.fertilized && self.special_care_task_id.is_none()
    }
}

/// One extra photo in a plant's care diary. The profile photo remains
/// `Plant::photo_path`; diary photos are ordered by `added_at` and carry a
/// stable id so devices can resolve their own local files during sync.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiaryPhoto {
    pub id: String,
    /// Device-local path. `None` if a sync/backup reference could not be
    /// resolved on this device (the entry stays visible as missing).
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default = "utc_now")]
    pub added_at: DateTime<Utc>,
}

impl DiaryPhoto {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            path: Some(path.into()),
            added_at: Utc::now(),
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
    /// USDA-Winterhärtezone (3–12). Nur für Länder mit so großer Spreizung,
    /// dass ein Landeswert nichts taugt (US, CA, AU, CN, RU).
    #[serde(default)]
    pub usda_zone: Option<u8>,
    /// Vacation / care pause: reminders and due highlighting stay quiet while
    /// today is before this date. On that date (the return day) all plants
    /// whose watering/fertilizing fell due during the pause are shown bundled.
    /// Device-local, therefore not part of the portable backup bundle.
    #[serde(default)]
    pub care_pause_until: Option<NaiveDate>,
    /// `true` = show the Special Care button and the extra care tasks;
    /// `false` = watering-only mode (Special Care never appears, including the
    /// former standalone fertilizing button). Device-local.
    #[serde(default = "default_true")]
    pub special_care_enabled: bool,
    /// `true` = show the plant diary icon and allow diary photos/entries.
    /// Off by default because photos increase local storage and sync
    /// bandwidth. Device-local (not part of portable backups).
    #[serde(default)]
    pub diary_enabled: bool,
    /// `true` = show the optional collection fields added in #20 (exact
    /// location, barcode, price, purchase date, tags, general notes) in the
    /// add/edit/detail views and show the collection statistics button.
    /// Off by default; device-local like the other view switches.
    #[serde(default)]
    pub extra_fields_enabled: bool,
    /// Legacy: die Klimatisierung war früher eine Haushalts-Einstellung und
    /// ist jetzt eine Eigenschaft der Pflanze (`Plant::air_conditioned`). Das
    /// Feld bleibt nur für Backup-Kompatibilität und wird nicht mehr benutzt.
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
            usda_zone: None,
            care_pause_until: None,
            special_care_enabled: true,
            diary_enabled: false,
            extra_fields_enabled: false,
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
