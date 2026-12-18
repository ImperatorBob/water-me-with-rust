use anyhow::{bail, Context, Result};
use chrono::{Datelike, Duration, Utc};
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::Path;
use water_me_core::backup::{self, BackupBundle};
use water_me_core::catalog::{self, hardiness};
use water_me_core::cloud::{self, CloudProvider, ProviderKind};
use water_me_core::model::*;
use water_me_core::store::Store;
use water_me_core::sync::SyncEngine;
use water_me_core::trend;
use water_me_core::warnings;

#[derive(Parser)]
#[command(
    name = "water-me",
    version,
    about = "Water Me – Pflanzenbewässerung, neu in Rust"
)]
struct Cli {
    /// Pfad zur SQLite-Datenbank
    #[arg(long, global = true, default_value = "water-me.db")]
    db: String,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Pflanzen verwalten
    Plant(PlantCmd),
    /// Gießvorgang erfassen
    Water(WaterArgs),
    /// Fälligkeit verschieben (Erde noch feuchter als gedacht), 1-10 Tage
    Snooze {
        /// Name oder UUID der Pflanze
        plant: String,
        /// Tage, um die die Fälligkeit nach hinten rückt (1-10)
        days: u32,
    },
    /// Fällige Pflanzen anzeigen
    Due {
        #[arg(long)]
        json: bool,
    },
    /// Intervall-Vorschläge aus dem tatsächlichen Gießrhythmus anzeigen
    Trend {
        /// Nur diese Pflanze prüfen
        plant: Option<String>,
        /// Vorschlag direkt übernehmen (braucht eine Pflanze)
        #[arg(long)]
        apply: bool,
    },
    /// Standort einer Pflanze ändern (drinnen / saisonal draußen / ganzjährig draußen)
    Location {
        /// Name oder UUID der Pflanze
        plant: String,
        /// Standort
        #[arg(value_enum)]
        location: LocationArg,
        /// Klimatisierter Raum (nur drinnen wirksam)
        #[arg(long)]
        ac: bool,
        /// Im Winter geheizt (drinnen bzw. saisonal draußen)
        #[arg(long)]
        heated: bool,
        /// Heizung im Winter wieder aus
        #[arg(long, conflicts_with = "heated")]
        no_heated: bool,
        /// Licht am Standort: low, indirect, bright, direct (Standard: bisheriger Wert)
        #[arg(long)]
        light: Option<String>,
    },
    /// Frost-Warnungen für ganzjährig draußen stehende Pflanzen
    Warnings,
    /// Land (ISO 3166-1 alpha-2) und optional die USDA-Winterhärtezone setzen
    Climate {
        /// Land, z. B. DE, AT, US
        country: Option<String>,
        /// USDA-Zone 3-12 (nur für US, CA, AU, CN, RU nötig)
        #[arg(long)]
        zone: Option<u8>,
    },
    /// Gieß-Historie anzeigen
    History(HistoryArgs),
    /// Arten-Katalog (Gieß-Datenbank)
    Species(SpeciesCmd),
    /// Backup exportieren / importieren
    Backup(BackupCmd),
    /// Cloud-Anbieter und Synchronisierung
    Cloud(CloudCmd),
    /// Kurzstatistik
    Stats,
    /// Beispieldaten anlegen
    Demo,
}

#[derive(Args)]
struct PlantCmd {
    #[command(subcommand)]
    action: PlantAction,
}

#[derive(Subcommand)]
enum PlantAction {
    /// Pflanze anlegen
    Add(PlantAddArgs),
    /// Pflanzen auflisten
    List {
        #[arg(long)]
        all: bool,
    },
    /// Pflanze als JSON anzeigen
    Show { name: String },
    /// Pflanze archivieren
    Archive { name: String },
}

#[derive(Args)]
struct PlantAddArgs {
    #[arg(long)]
    name: String,
    /// Schlüssel aus dem Arten-Katalog (z.B. `monstera`)
    #[arg(long)]
    species: Option<String>,
    #[arg(long, default_value = "")]
    room: String,
    #[arg(long)]
    interval_days: Option<u32>,
    #[arg(long)]
    amount_ml: Option<u32>,
    #[arg(long, default_value = "")]
    notes: String,
    #[arg(long, value_delimiter = ',')]
    tags: Vec<String>,
    /// Standort: drinnen, saisonal draußen oder ganzjährig draußen
    #[arg(long, value_enum, default_value_t = LocationArg::Indoor)]
    location: LocationArg,
    /// Klimatisierter Raum (nur bei `--location indoor` wirksam)
    #[arg(long)]
    ac: bool,
    /// Im Winter geheizt (drinnen bzw. saisonal draußen)
    #[arg(long)]
    heated: bool,
    /// Licht am Standort: low, indirect, bright, direct (Standard: Art-Vorschlag)
    #[arg(long)]
    light: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum LocationArg {
    /// Zimmerpflanze
    Indoor,
    /// Im Sommer draußen, im Winter drinnen
    Seasonal,
    /// Ganzjährig draußen
    YearRound,
}

impl LocationArg {
    fn into_core(self) -> PlantLocation {
        match self {
            LocationArg::Indoor => PlantLocation::Indoor,
            LocationArg::Seasonal => PlantLocation::OutdoorSeasonal,
            LocationArg::YearRound => PlantLocation::OutdoorYearRound,
        }
    }
}

impl std::fmt::Display for LocationArg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            LocationArg::Indoor => "indoor",
            LocationArg::Seasonal => "seasonal",
            LocationArg::YearRound => "year-round",
        })
    }
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum MethodArg {
    Top,
    Bottom,
    Soak,
    Spray,
}

impl MethodArg {
    fn into_core(self) -> WateringMethod {
        match self {
            MethodArg::Top => WateringMethod::Top,
            MethodArg::Bottom => WateringMethod::Bottom,
            MethodArg::Soak => WateringMethod::Soak,
            MethodArg::Spray => WateringMethod::Spray,
        }
    }
}

#[derive(Args)]
struct WaterArgs {
    /// Name oder UUID der Pflanze
    plant: String,
    #[arg(long)]
    amount_ml: Option<u32>,
    #[arg(long, value_enum, default_value_t = MethodArg::Top)]
    method: MethodArg,
    #[arg(long)]
    fertilized: bool,
    #[arg(long, default_value = "")]
    notes: String,
    /// Gießdatum nachtragen (JJJJ-MM-TT), Standard ist jetzt
    #[arg(long)]
    at: Option<String>,
}

#[derive(Args)]
struct HistoryArgs {
    /// Name oder UUID der Pflanze
    plant: String,
    #[arg(long, default_value_t = 20)]
    limit: usize,
}

#[derive(Args)]
struct SpeciesCmd {
    #[command(subcommand)]
    action: SpeciesAction,
}

#[derive(Subcommand)]
enum SpeciesAction {
    /// Katalog auflisten
    List,
    /// Eigenen Art-Eintrag anlegen
    Add {
        #[arg(long)]
        key: String,
        #[arg(long)]
        name: String,
        #[arg(long, default_value_t = 7)]
        interval_days: u32,
        #[arg(long, default_value_t = 250)]
        amount_ml: u32,
        #[arg(long, default_value = "")]
        notes: String,
    },
}

#[derive(Args)]
struct BackupCmd {
    #[command(subcommand)]
    action: BackupAction,
}

#[derive(Subcommand)]
enum BackupAction {
    /// Portables JSON-Backup schreiben
    Export {
        #[arg(long)]
        out: String,
    },
    /// JSON-Backup importieren (Merge, keine Duplikate)
    Import {
        #[arg(long = "in")]
        input: String,
    },
}

#[derive(Args)]
struct CloudCmd {
    #[command(subcommand)]
    action: CloudAction,
}

#[derive(Subcommand)]
enum CloudAction {
    /// Anbieter und Status auflisten
    Providers,
    /// Lokalen Backup-Ordner festlegen
    Configure {
        #[arg(long)]
        path: String,
    },
    /// Backup hochladen
    Backup {
        #[arg(long, default_value = "local")]
        provider: String,
    },
    /// Vollständige Synchronisierung (pull → merge → push)
    Sync {
        #[arg(long, default_value = "local")]
        provider: String,
    },
    /// Remote-Backups auflisten
    List {
        #[arg(long, default_value = "local")]
        provider: String,
    },
    /// Letztes Remote-Backup wiederherstellen
    Restore {
        #[arg(long, default_value = "local")]
        provider: String,
    },
}

fn one_plant(store: &Store, needle: &str) -> Result<Plant> {
    let matches = store.find_plant(needle)?;
    match matches.len() {
        0 => bail!("keine Pflanze gefunden für '{needle}'"),
        1 => Ok(matches.into_iter().next().expect("exactly one match")),
        _ => bail!("mehrdeutig: {} Treffer für '{needle}'", matches.len()),
    }
}

fn open_provider(kind: ProviderKind, store: &Store) -> Result<Box<dyn CloudProvider>> {
    let settings = store.settings()?;
    let credentials = cloud::CloudCredentials::from_env();
    let transport: Option<Box<dyn cloud::HttpTransport>> = if kind.needs_transport() {
        Some(Box::new(water_me_http::UreqTransport::new()))
    } else {
        None
    };
    Ok(cloud::create_provider(
        kind,
        settings.local_backup_dir.as_deref(),
        &credentials,
        transport,
    )?)
}

fn print_merge(report: &water_me_core::backup::MergeReport) {
    println!(
        "Merge: +{} Pflanzen, ~{} Pflanzen, +{} Events, +{} Arten, {} Konflikte",
        report.plants_added,
        report.plants_updated,
        report.events_added,
        report.species_added,
        report.conflicts.len()
    );
    for conflict in &report.conflicts {
        println!(
            "  ! {} {}: {}",
            conflict.entity, conflict.id, conflict.detail
        );
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let store = Store::open(&cli.db).context("Datenbank konnte nicht geöffnet werden")?;

    match cli.command {
        Command::Plant(cmd) => match cmd.action {
            PlantAction::Add(a) => {
                let mut plant = Plant::new(a.name.as_str());
                plant.room = a.room.clone();
                plant.notes = a.notes.clone();
                plant.tags = a.tags.clone();
                plant.location = a.location.into_core();
                plant.air_conditioned = a.ac && !plant.location.is_outdoor();
                plant.heated_in_winter = a.heated && !plant.location.is_year_round_outdoor();
                if let Some(raw) = &a.light {
                    plant.light = LightLevel::parse(raw).with_context(|| {
                        format!("unbekanntes Licht '{raw}' (low, indirect, bright, direct)")
                    })?;
                }
                if let Some(key) = &a.species {
                    match store.species_by_key(key)? {
                        Some(profile) => {
                            plant.species_key = Some(profile.key.clone());
                            plant.species_display = profile.display_name.clone();
                            plant.schedule = profile.default_schedule.clone();
                            if a.light.is_none() {
                                if let Some(care) = catalog::find(&profile.key) {
                                    plant.light = care.light;
                                }
                            }
                        }
                        None => plant.species_display = key.clone(),
                    }
                }
                // The stored profile follows the plant's location, light and
                // winter heating (outdoor evaporation/rest, sun vs. shade).
                if let Some(care) = plant.species_key.as_deref().and_then(catalog::find) {
                    let profile = catalog::PlantClimate::from_plant(&plant);
                    plant.schedule.seasonal_factors = catalog::seasonal_factors_for(care, profile);
                    if plant.special_care_tasks.is_empty() {
                        plant.special_care_tasks = catalog::default_special_care_tasks(care);
                    }
                }
                if let Some(days) = a.interval_days {
                    plant.schedule.base_interval_days = Some(days);
                    plant.schedule.interval_days = days;
                }
                if let Some(ml) = a.amount_ml {
                    plant.schedule.amount_ml = ml;
                }
                let now = Utc::now();
                let climate = store.climate_for(&plant, now)?;
                plant.schedule.interval_days = climate.effective_days(&plant.schedule, now.month());
                store.upsert_plant(&plant)?;
                println!(
                    "✓ {} ({}) – {} – {} Tage",
                    plant.name,
                    plant.id,
                    plant.location.as_str(),
                    plant.schedule.interval_days
                );
                if let Some(warning) = warnings::outdoor_warning(
                    store.settings()?.country.as_deref().unwrap_or_default(),
                    store.settings()?.usda_zone,
                    plant.location,
                    plant.species_key.as_deref(),
                    warnings::age_years(plant.acquired_on, now.date_naive()),
                ) {
                    println!("  ! {}", warnings::describe(&warning));
                }
            }
            PlantAction::List { all } => {
                let plants = store.plants(all)?;
                if plants.is_empty() {
                    println!("Noch keine Pflanzen. z.B.: water-me plant add --name Monstera");
                }
                for p in plants {
                    let species = if p.species_display.is_empty() {
                        "-"
                    } else {
                        &p.species_display
                    };
                    let short = p.id.to_string();
                    println!(
                        "{:<20} {:<18} {:<18} {:>3} Tage {:>4} ml  {:<14} {}  {}",
                        p.name,
                        species,
                        p.location.as_str(),
                        p.schedule.interval_days,
                        p.schedule.amount_ml,
                        p.room,
                        &short[..8],
                        if p.archived { "[archiviert]" } else { "" }
                    );
                }
            }
            PlantAction::Show { name } => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&one_plant(&store, &name)?)?
                );
            }
            PlantAction::Archive { name } => {
                let mut plant = one_plant(&store, &name)?;
                plant.archived = true;
                plant.touch();
                store.upsert_plant(&plant)?;
                println!("archiviert: {}", plant.name);
            }
        },

        Command::Water(a) => {
            let plant = one_plant(&store, &a.plant)?;
            let mut event =
                WateringEvent::new(plant.id, a.amount_ml.unwrap_or(plant.schedule.amount_ml));
            event.method = a.method.into_core();
            event.fertilized = a.fertilized;
            event.notes = a.notes.clone();
            if let Some(at) = &a.at {
                // Backdated waterings must not look like they happened today:
                // the gap analysis reads `occurred_at`.
                let date = chrono::NaiveDate::parse_from_str(at, "%Y-%m-%d")
                    .with_context(|| format!("ungültiges Datum '{at}' (JJJJ-MM-TT)"))?;
                event.occurred_at = date
                    .and_hms_opt(12, 0, 0)
                    .context("ungültige Uhrzeit")?
                    .and_utc();
            }
            store.add_event(&event)?;
            store.clear_snooze(plant.id)?;
            println!("✓ {} gegossen: {} ml", plant.name, event.amount_ml);
        }

        Command::Snooze { plant, days } => {
            if !(Store::SNOOZE_MIN_DAYS..=Store::SNOOZE_MAX_DAYS).contains(&days) {
                anyhow::bail!(
                    "Tage müssen zwischen {} und {} liegen",
                    Store::SNOOZE_MIN_DAYS,
                    Store::SNOOZE_MAX_DAYS
                );
            }
            let found = one_plant(&store, &plant)?;
            let snoozed = store.snooze(found.id, days, Utc::now())?;
            let until = snoozed
                .snoozed_until
                .map(|d| d.format("%Y-%m-%d").to_string())
                .unwrap_or_else(|| "?".to_string());
            println!(
                "{}: Fälligkeit um {days} Tag(e) verschoben, nächste Kontrolle {until}",
                snoozed.name
            );
        }

        Command::Trend { plant, apply } => {
            let plants = match plant {
                Some(needle) => vec![one_plant(&store, &needle)?],
                None => store.plants(false)?,
            };
            let mut found = 0;
            for p in plants {
                let Some(trend) = store.interval_trend(p.id)? else {
                    continue;
                };
                found += 1;
                let when = match trend.direction {
                    trend::TrendDirection::Later => "später",
                    trend::TrendDirection::Earlier => "früher",
                };
                let now = Utc::now();
                let climate = store.climate_for(&p, now)?;
                let mut proposed = p.schedule.clone();
                proposed.base_interval_days = Some(trend.suggested_base_days);
                let new_effective = climate.effective_days(&proposed, now.month());
                println!(
                    "{:<20} {}x {} als geplant (Ø {} statt {} Tage) -> {} Tage",
                    p.name,
                    trend.consecutive,
                    when,
                    trend.average_gap_days,
                    p.schedule.interval_days,
                    new_effective
                );
                if apply {
                    let mut updated = p.clone();
                    updated.schedule.base_interval_days = Some(trend.suggested_base_days);
                    updated.schedule.interval_days = new_effective;
                    updated.trend_baseline_at = Some(now);
                    updated.touch();
                    store.upsert_plant(&updated)?;
                    println!(
                        "  übernommen: Basis {} Tage, aktuell {} Tage",
                        trend.suggested_base_days, new_effective
                    );
                }
            }
            if found == 0 {
                println!("Keine Abweichung erkannt – alles im geplanten Rhythmus.");
            }
        }

        Command::Location {
            plant,
            location,
            ac,
            heated,
            no_heated,
            light,
        } => {
            let found = one_plant(&store, &plant)?;
            let now = Utc::now();
            let mut profile = catalog::PlantClimate::from_plant(&found);
            profile.location = location.into_core();
            if heated {
                profile.heated_in_winter = true;
            } else if no_heated {
                profile.heated_in_winter = false;
            }
            if let Some(raw) = &light {
                profile.light = LightLevel::parse(raw).with_context(|| {
                    format!("unbekanntes Licht '{raw}' (low, indirect, bright, direct)")
                })?;
            }
            let updated = store.set_plant_profile(found.id, profile, ac, now)?;
            println!(
                "{}: {} · Licht {} · {} Tage bis zur nächsten Kontrolle",
                updated.name,
                updated.location.as_str(),
                updated.light.as_str(),
                updated.schedule.interval_days
            );
            if updated.air_conditioned {
                println!("  Raum klimatisiert: Sommerhitze verkürzt das Intervall nicht.");
            }
            if updated.winter_heating_applies() {
                println!(
                    "  Im Winter geheizt: trockene Heizungsluft verkürzt das Winterintervall."
                );
            }
            let settings = store.settings()?;
            if let Some(warning) = warnings::outdoor_warning(
                settings.country.as_deref().unwrap_or_default(),
                settings.usda_zone,
                updated.location,
                updated.species_key.as_deref(),
                warnings::age_years(updated.acquired_on, now.date_naive()),
            ) {
                println!("  ! {}", warnings::describe(&warning));
            }
        }

        Command::Warnings => {
            let settings = store.settings()?;
            let country = settings.country.clone().unwrap_or_default();
            let now = Utc::now();
            if hardiness::needs_zone(&country) && settings.usda_zone.is_none() {
                println!(
                    "Für {country} fehlt die USDA-Zone – z. B. 'water-me climate {country} --zone 8'."
                );
            }
            let mut count = 0;
            for plant in store.plants(false)? {
                if let Some(warning) = warnings::outdoor_warning(
                    &country,
                    settings.usda_zone,
                    plant.location,
                    plant.species_key.as_deref(),
                    warnings::age_years(plant.acquired_on, now.date_naive()),
                ) {
                    count += 1;
                    println!("{:<20} {}", plant.name, warnings::describe(&warning));
                }
            }
            if count == 0 {
                println!(
                    "Keine Frost-Warnungen: alle ganzjährig draußen stehenden Pflanzen passen."
                );
            }
        }

        Command::Climate { country, zone } => {
            let mut settings = store.settings()?;
            if let Some(code) = country {
                let code = code.trim().to_uppercase();
                if code.len() != 2 {
                    bail!("Land muss ein ISO-3166-1-alpha-2-Code sein (z. B. DE)");
                }
                settings.country = Some(code);
            }
            if let Some(value) = zone {
                if !(hardiness::MIN_ZONE..=hardiness::MAX_ZONE).contains(&value) {
                    bail!(
                        "USDA-Zone muss zwischen {} und {} liegen",
                        hardiness::MIN_ZONE,
                        hardiness::MAX_ZONE
                    );
                }
                settings.usda_zone = Some(value);
            }
            store.set_settings(&settings)?;
            let now = Utc::now();
            let recalculated = store.refresh_schedules(now)?;
            println!(
                "✓ Land {}, Zone {} – {} Pflanzen neu berechnet",
                settings.country.as_deref().unwrap_or("-"),
                settings
                    .usda_zone
                    .map(|z| z.to_string())
                    .unwrap_or_else(|| "-".to_string()),
                recalculated
            );
            // A new country or zone can flip the frost verdict of plants that
            // stay outside all year — show it right away instead of leaving
            // them silently wrong.
            let country = settings.country.clone().unwrap_or_default();
            if hardiness::needs_zone(&country) && settings.usda_zone.is_none() {
                println!("  Für {country} fehlt die USDA-Zone – ohne Zone wird nicht gewarnt.");
            }
            for plant in store.plants(false)? {
                if let Some(warning) = warnings::outdoor_warning(
                    &country,
                    settings.usda_zone,
                    plant.location,
                    plant.species_key.as_deref(),
                    warnings::age_years(plant.acquired_on, now.date_naive()),
                ) {
                    println!("  ! {}: {}", plant.name, warnings::describe(&warning));
                }
            }
        }

        Command::Due { json } => {
            let due = store.due(Utc::now())?;
            if json {
                println!("{}", serde_json::to_string_pretty(&due)?);
            } else if due.is_empty() {
                println!("Alles erledigt – nichts fällig.");
            } else {
                for d in due {
                    let last = d
                        .last_watered_at
                        .map(|t| t.format("%Y-%m-%d").to_string())
                        .unwrap_or_else(|| "nie".to_string());
                    println!(
                        "{:<20} fällig seit {} Tag(en) | zuletzt: {} | {} ml",
                        d.plant.name, d.days_overdue, last, d.plant.schedule.amount_ml
                    );
                }
            }
        }

        Command::History(a) => {
            let plant = one_plant(&store, &a.plant)?;
            let events = store.events(Some(plant.id), a.limit)?;
            if events.is_empty() {
                println!("Noch keine Gießvorgänge für {}.", plant.name);
            }
            for e in events {
                println!(
                    "{} | {:>4} ml | {:<7} | {}",
                    e.occurred_at.format("%Y-%m-%d %H:%M"),
                    e.amount_ml,
                    format!("{:?}", e.method),
                    e.notes
                );
            }
        }

        Command::Species(cmd) => match cmd.action {
            SpeciesAction::List => {
                for s in store.species()? {
                    let winter = hardiness::hardiness(&s.key)
                        .map(|band| format!("{} ({} °C)", band.as_str(), band.min_temp_c()))
                        .unwrap_or_else(|| "-".to_string());
                    println!(
                        "{:<14} {:<20} {:>3} Tage {:>4} ml  {:<8} {:<22} {}",
                        s.key,
                        s.display_name,
                        s.default_schedule.interval_days,
                        s.default_schedule.amount_ml,
                        if s.builtin { "builtin" } else { "custom" },
                        winter,
                        s.water_notes
                    );
                }
            }
            SpeciesAction::Add {
                key,
                name,
                interval_days,
                amount_ml,
                notes,
            } => {
                let profile = SpeciesProfile {
                    key: key.clone(),
                    display_name: name.clone(),
                    botanical_name: None,
                    water_notes: notes.clone(),
                    light: LightLevel::default(),
                    default_schedule: WateringSchedule {
                        interval_days,
                        amount_ml,
                        ..WateringSchedule::default()
                    },
                    builtin: false,
                    updated_at: Utc::now(),
                };
                store.upsert_species(&profile)?;
                println!("✓ Art '{name}' ({key}) angelegt");
            }
        },

        Command::Backup(cmd) => match cmd.action {
            BackupAction::Export { out } => {
                if let Some(parent) = Path::new(&out).parent() {
                    if !parent.as_os_str().is_empty() {
                        std::fs::create_dir_all(parent)?;
                    }
                }
                let bundle = backup::export_bundle(&store)?;
                std::fs::write(&out, bundle.to_json()?)?;
                println!(
                    "✓ Backup '{}' ({} Pflanzen, {} Events, Schema v{})",
                    out,
                    bundle.plants.len(),
                    bundle.events.len(),
                    bundle.schema_version
                );
            }
            BackupAction::Import { input } => {
                let text = std::fs::read_to_string(&input)?;
                let bundle = BackupBundle::from_json(&text)?;
                print_merge(&backup::import_bundle(&store, &bundle)?);
            }
        },

        Command::Cloud(cmd) => match cmd.action {
            CloudAction::Providers => {
                let credentials = cloud::CloudCredentials::from_env();
                for (kind, status) in cloud::provider_catalog() {
                    let auth = if kind.needs_transport() {
                        if credentials.has(kind) {
                            "Credentials OK"
                        } else {
                            "Credentials fehlen"
                        }
                    } else {
                        "-"
                    };
                    println!(
                        "{:<14} {:<12} {:<14} {}",
                        kind.id(),
                        status,
                        auth,
                        kind.display_name()
                    );
                }
                println!();
                println!(
                    "Credentials: WATER_ME_*_TOKEN / WATER_ME_WEBDAV_* / WATER_ME_S3_* / WATER_ME_BACKUP_KEY"
                );
            }
            CloudAction::Configure { path } => {
                let mut settings = store.settings()?;
                settings.local_backup_dir = Some(path.clone());
                settings.preferred_provider = Some("local".to_string());
                store.set_settings(&settings)?;
                println!("✓ lokaler Backup-Ordner: {path}");
            }
            CloudAction::Backup { provider } => {
                let kind = ProviderKind::parse(&provider)?;
                let p = open_provider(kind, &store)?;
                let report = SyncEngine::new(&store, p.as_ref()).backup()?;
                println!("✓ hochgeladen: {:?}", report.pushed_to);
            }
            CloudAction::Sync { provider } => {
                let kind = ProviderKind::parse(&provider)?;
                let p = open_provider(kind, &store)?;
                let report = SyncEngine::new(&store, p.as_ref()).sync()?;
                println!("✓ Sync über {}", report.provider);
                println!("  gezogen: {:?}", report.pulled_from);
                println!("  gepusht: {:?}", report.pushed_to);
                print_merge(&report.merge);
            }
            CloudAction::List { provider } => {
                let kind = ProviderKind::parse(&provider)?;
                let p = open_provider(kind, &store)?;
                let list = p.list_backups()?;
                if list.is_empty() {
                    println!("Keine Remote-Backups vorhanden.");
                }
                for b in list {
                    println!(
                        "{:<40} {:>8} Bytes  {}",
                        b.name,
                        b.size_bytes,
                        b.created_at
                            .map(|t| t.to_rfc3339())
                            .unwrap_or_else(|| "-".to_string())
                    );
                }
            }
            CloudAction::Restore { provider } => {
                let kind = ProviderKind::parse(&provider)?;
                let p = open_provider(kind, &store)?;
                let report = SyncEngine::new(&store, p.as_ref()).restore_latest()?;
                println!("✓ wiederhergestellt aus {:?}", report.pulled_from);
                print_merge(&report.merge);
            }
        },

        Command::Stats => {
            let settings = store.settings()?;
            let plants = store.plants(false)?;
            println!("Pflanzen (aktiv) : {}", plants.len());
            println!(
                "  drinnen        : {}",
                plants.iter().filter(|p| !p.location.is_outdoor()).count()
            );
            println!(
                "  saisonal draußen: {}",
                plants
                    .iter()
                    .filter(|p| p.location == PlantLocation::OutdoorSeasonal)
                    .count()
            );
            println!(
                "  ganzjährig draußen: {}",
                plants
                    .iter()
                    .filter(|p| p.location.is_year_round_outdoor())
                    .count()
            );
            println!(
                "  klimatisiert   : {}",
                plants.iter().filter(|p| p.air_conditioned).count()
            );
            println!(
                "  im Winter geheizt: {}",
                plants.iter().filter(|p| p.winter_heating_applies()).count()
            );
            println!("Gießvorgänge    : {}", store.all_events()?.len());
            println!("Arten im Katalog: {}", store.species()?.len());
            println!("Fällig          : {}", store.due(Utc::now())?.len());
            println!(
                "Klima           : {} / {}{}",
                settings.country.as_deref().unwrap_or("-"),
                Utc::now().month(),
                if hardiness::needs_zone(settings.country.as_deref().unwrap_or_default()) {
                    format!(
                        " (USDA-Zone {})",
                        settings
                            .usda_zone
                            .map(|z| z.to_string())
                            .unwrap_or_else(|| "fehlt".to_string())
                    )
                } else {
                    String::new()
                }
            );
            println!("Gerät           : {}", settings.device_id);
            println!(
                "Letzter Sync    : {}",
                settings
                    .last_sync_at
                    .map(|t| t.to_rfc3339())
                    .unwrap_or_else(|| "nie".to_string())
            );
        }

        Command::Demo => {
            let samples = [
                ("Monstera", "monstera", "Wohnzimmer", PlantLocation::Indoor),
                (
                    "Bogenhanf",
                    "sansevieria",
                    "Schlafzimmer",
                    PlantLocation::Indoor,
                ),
                ("Gummibaum", "ficus", "Büro", PlantLocation::Indoor),
                // A balcony plant showcases the outdoor profile and the
                // (non-blocking) frost warning for a tender species.
                (
                    "Balkonmonstera",
                    "monstera",
                    "Balkon",
                    PlantLocation::OutdoorSeasonal,
                ),
            ];
            let now = Utc::now();
            for (name, key, room, location) in samples {
                if !store.find_plant(name)?.is_empty() {
                    continue;
                }
                let mut plant = Plant::new(name);
                plant.room = room.to_string();
                plant.location = location;
                if let Some(profile) = store.species_by_key(key)? {
                    plant.species_key = Some(profile.key.clone());
                    plant.species_display = profile.display_name.clone();
                    plant.schedule = profile.default_schedule.clone();
                    if let Some(care) = catalog::find(&profile.key) {
                        plant.light = care.light;
                        let plant_profile = catalog::PlantClimate::from_plant(&plant);
                        plant.schedule.seasonal_factors =
                            catalog::seasonal_factors_for(care, plant_profile);
                    }
                }
                let climate = store.climate_for(&plant, now)?;
                plant.schedule.interval_days = climate.effective_days(&plant.schedule, now.month());
                store.upsert_plant(&plant)?;
                let mut event = WateringEvent::new(plant.id, plant.schedule.amount_ml);
                // Bewusst überfällig, damit `water-me due` das Feature zeigt
                // (saisonale Faktoren verlängern das Intervall im Winter).
                event.occurred_at =
                    Utc::now() - Duration::days(i64::from(plant.schedule.interval_days) * 2);
                store.add_event(&event)?;
            }
            println!("✓ Demo-Daten angelegt. 'water-me due' zeigt die Fälligkeiten.");
            println!("  'water-me warnings' zeigt Frost-Hinweise (falls vorhanden).");
        }
    }

    Ok(())
}
