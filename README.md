# Water Me (Rust Rewrite)

> *„Don't forget to water your plants."* — neu geschrieben in Rust.

Dieses Repo ist der **Rust-Neuaufbau** der Flutter-App *Water Me*
(Fork von [`abertschi/water-me`](https://github.com/abertschi/water-me)).
Ziel ist eine plattform-unabhängige, FFI-freundliche Kernbibliothek als
Fundament für eine spätere **Android-/iOS-App**, mit einer deutlich
umfangreicheren Gieß-Datenbank sowie Backup & Synchronisierung über Google
Drive und weitere Cloud-Dienste.

Der ursprüngliche Flutter-Stand liegt unverändert auf dem Branch
**`legacy/flutter`**.

## Status

| Bereich | Stand |
|---|---|
| `water-me-core` (Modell, SQLite, Backup/Merge, Sync-Engine) | ✅ lauffähig, getestet |
| `water-me` CLI | ✅ lauffähig |
| Lokaler Cloud-Provider (Ordner) | ✅ vollständig |
| Google Drive / Dropbox / OneDrive / WebDAV / S3 | 🧩 Schnittstelle + Gerüst, OAuth/HTTP offen |
| Mobile-Bindings (UniFFI → Kotlin/Swift), UI, Notifications | ⏳ geplant |

## Schnellstart

```powershell
cargo build --workspace
cargo test --workspace

# Datenbank initialisieren + Beispieldaten
cargo run -p water-me-cli -- --db water-me.db demo
cargo run -p water-me-cli -- --db water-me.db plant list
cargo run -p water-me-cli -- --db water-me.db due
```

Das Binary heißt `water-me` (`target/debug/water-me.exe` unter Windows).
Ohne `--db` wird `water-me.db` im aktuellen Verzeichnis verwendet.

## CLI-Beispiele

```powershell
# Pflanze aus dem Arten-Katalog anlegen (übernimmt Gießplan)
water-me plant add --name "Monstera Ecke" --species monstera --room Wohnzimmer --tags gross,gruen
water-me plant list
water-me plant show "Monstera"

# Gießen
water-me water "Monstera" --amount-ml 400 --method bottom --fertilized
water-me history "Monstera" --limit 10
water-me due --json

# Arten-Katalog erweitern
water-me species list
water-me species add --key calathea --name Kalathee --interval-days 5 --amount-ml 200

# Portables Backup (JSON)
water-me backup export --out backups/snapshot.json
water-me backup import --in backups/snapshot.json

# Cloud / Sync
water-me cloud providers
water-me cloud configure --path ./backups
water-me cloud backup --provider local
water-me cloud sync --provider local
water-me cloud list --provider local
water-me cloud restore --provider local
```

Standardmäßig landen lokale Backups in `./backups/`; mit `cloud configure
--path` wird der Ordner in den geräteeigenen Einstellungen gespeichert.

## Architektur

```
crates/
├── water-me-core/     # Bibliothek: kein UI, kein Async, keine OS-Abhängigkeit
│   ├── model.rs       # Pflanzen, Gießpläne, Events, Arten-Katalog, Settings
│   ├── store.rs       # SQLite (rusqlite, bundled) + Fälligkeitsberechnung
│   ├── backup.rs       # portables JSON-Bundle + deterministische Merge-Policy
│   ├── cloud.rs       # CloudProvider-Trait, ProviderKind, Local/Drive-Gerüst
│   └── sync.rs        # backup / restore / zwei-Wege-Sync + Retention
└── water-me-cli/      # clap-Frontend für den Kern
```

Ausführlich: **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** — inklusive
Mobile-Bindung, Schema-Versionierung und Anleitung für neue Cloud-Anbieter.

### Backup & Merge

Ein Backup ist eine lesbare `BackupBundle`-JSON-Datei mit
`format = "water-me/backup"`, `schema_version`, `device_id`, `sequence`,
Pflanzen, Events und Arten. Gerätespezifische Einstellungen (Tokens, Pfade,
Geräte-ID als Identität) werden bewusst **nicht** mitgesichert.

Merge-Regeln (in `backup::import_bundle`):

- **Gieß-Events** sind append-only und werden per UUID dedupliziert.
- **Pflanzen / Arten** nutzen *Last-Write-Wins* über `updated_at`
  (nach Änderungen `Plant::touch()` aufrufen).
- Gleiche Zeitstempel, aber unterschiedliche Inhalte → Konflikt-Eintrag,
  lokale Version bleibt erhalten (kein stiller Datenverlust).

`SyncEngine::sync()` = neuste Remote-Datei ziehen → mergen → gemergten Stand
hochladen → alte Snapshots bis auf die letzten 10 entfernen.

### Cloud-Anbieter

| Anbieter | ID | Status |
|---|---|---|
| Lokaler Ordner | `local` | ✅ Referenzimplementierung, voll funktionsfähig |
| Google Drive | `google-drive` | 🧩 `GoogleDriveProvider` + Endpunkt-Konstanten (`cloud::google_drive`), OAuth/HTTP offen |
| Dropbox | `dropbox` | 🧩 `PlannedProvider` |
| OneDrive | `onedrive` | 🧩 `PlannedProvider` |
| WebDAV | `webdav` | 🧩 `PlannedProvider` |
| S3 / kompatibel | `s3` | 🧩 `PlannedProvider` |

Jeder weitere Anbieter ist **ein** `impl CloudProvider` plus ein
`ProviderKind`-Variant — die Sync-Engine bleibt unverändert.

## Prüfungen

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Dieselben Schritte laufen in der GitHub Action `.github/workflows/ci.yml`
und sind als projektlokaler OpenCode-Skill **`@rust-check`** sowie in
`AGENTS.md` hinterlegt.

## Lizenz

`LICENSE` ist die GPLv3 des ursprünglichen Projekts und wurde aus dem Fork
übernommen. Für den Neuaufbau gilt sie fort, solange sie nicht bewusst durch
eine andere Lizenz ersetzt wird — bei einer Änderung bitte auch
`license` in `Cargo.toml` anpassen.
