use anyhow::{bail, Context, Result};
use chrono::{Datelike, Duration, Utc};
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::Path;
use water_me_core::backup::{self, BackupBundle};
use water_me_core::cloud::{self, CloudProvider, ProviderKind};
use water_me_core::model::*;
use water_me_core::store::Store;
use water_me_core::sync::SyncEngine;
use water_me_core::trend;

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
                if let Some(key) = &a.species {
                    match store.species_by_key(key)? {
                        Some(profile) => {
                            plant.species_key = Some(profile.key.clone());
                            plant.species_display = profile.display_name.clone();
                            plant.schedule = profile.default_schedule.clone();
                        }
                        None => plant.species_display = key.clone(),
                    }
                }
                if let Some(days) = a.interval_days {
                    plant.schedule.interval_days = days;
                }
                if let Some(ml) = a.amount_ml {
                    plant.schedule.amount_ml = ml;
                }
                store.upsert_plant(&plant)?;
                println!("✓ {} ({})", plant.name, plant.id);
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
                        "{:<20} {:<18} {:>3} Tage {:>4} ml  {:<14} {}  {}",
                        p.name,
                        species,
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
                let climate = store.climate_at(now)?;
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
                    println!(
                        "{:<14} {:<20} {:>3} Tage {:>4} ml  {:<8} {}",
                        s.key,
                        s.display_name,
                        s.default_schedule.interval_days,
                        s.default_schedule.amount_ml,
                        if s.builtin { "builtin" } else { "custom" },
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
            println!("Pflanzen (aktiv) : {}", store.plants(false)?.len());
            println!("Gießvorgänge    : {}", store.all_events()?.len());
            println!("Arten im Katalog: {}", store.species()?.len());
            println!("Fällig          : {}", store.due(Utc::now())?.len());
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
                ("Monstera", "monstera", "Wohnzimmer"),
                ("Bogenhanf", "sansevieria", "Schlafzimmer"),
                ("Gummibaum", "ficus", "Büro"),
            ];
            for (name, key, room) in samples {
                if !store.find_plant(name)?.is_empty() {
                    continue;
                }
                let mut plant = Plant::new(name);
                plant.room = room.to_string();
                if let Some(profile) = store.species_by_key(key)? {
                    plant.species_key = Some(profile.key.clone());
                    plant.species_display = profile.display_name.clone();
                    plant.schedule = profile.default_schedule.clone();
                }
                store.upsert_plant(&plant)?;
                let mut event = WateringEvent::new(plant.id, plant.schedule.amount_ml);
                // Bewusst überfällig, damit `water-me due` das Feature zeigt
                // (saisonale Faktoren verlängern das Intervall im Winter).
                event.occurred_at =
                    Utc::now() - Duration::days(i64::from(plant.schedule.interval_days) * 2);
                store.add_event(&event)?;
            }
            println!("✓ Demo-Daten angelegt. 'water-me due' zeigt die Fälligkeiten.");
        }
    }

    Ok(())
}
