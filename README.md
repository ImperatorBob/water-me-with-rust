# Water Me (Rust Rewrite)

> *„Don't forget to water your plants."* — neu geschrieben in Rust.

Dieses Repo ist der **Rust-Neuaufbau** der Flutter-App *Water Me*
(Fork von [`abertschi/water-me`](https://github.com/abertschi/water-me)).
Ziel ist eine plattform-unabhängige, FFI-freundliche Kernbibliothek als
Fundament für eine spätere **Android-App**, mit einer deutlich
umfangreicheren Gieß-Datenbank sowie Backup & Synchronisierung über Google
Drive und weitere Cloud-Dienste.

Der ursprüngliche Flutter-Stand liegt unverändert auf dem Branch
**`legacy/flutter`**.

## Status

| Bereich | Stand |
|---|---|
| `water-me-core` (Modell, recherchierter Arten-Katalog, SQLite, Backup/Merge, Sync-Engine, REST-Provider) | ✅ lauffähig, getestet |
| `water-me-http` (synchroner `ureq`-Transport) | ✅ lauffähig |
| `water-me-oauth` (OAuth 2.0 PKCE + Token-Refresh) | ✅ lauffähig, offline getestet |
| `water-me-ffi` (UniFFI-Fassade inkl. OAuth-Funktionen) | ✅ lauffähig, Rust-Tests grün |
| Generierte Kotlin-Bindings + App-Templates | ✅ eingecheckt unter `bindings/` und `mobile/` |
| `water-me` CLI | ✅ lauffähig |
| Lokaler Cloud-Provider (Ordner) | ✅ vollständig |
| Google Drive / Dropbox / OneDrive | ✅ echte REST-Implementierung, OAuth-Token nötig |
| WebDAV / S3 (SigV4) | ✅ implementiert & offline getestet |
| E2E-Verschlüsselung (AES-256-GCM) | ✅ implementiert & getestet |
| Debug-APK (Compose-UI, SAF-Ordner-Sync, WorkManager, Notifications) | ✅ gebaut |
| Konflikt-UI, opt-in Release-Signing | ✅ |
| Arten-Katalog, Autofill, Land + Monat, Dünge-Erinnerung, Foto beim Anlegen | ✅ |
| Android-Sync über SAF-Ordner (Google Drive, OneDrive, Nextcloud, lokal) | ✅ ohne OAuth-Client-ID |
| Live-Sync der Rust-Provider mit echten Tokens (CLI/Desktop) | ⏳ benötigt eigene Credentials |
| 100 Arten, Umtopf-Hinweise in den Pflegehinweisen | ✅ |
| 4-Jahreszeiten-Profile + Neuberechnung bei Landes-/Monatswechsel | ✅ |
| Mehrsprachig: 6 × UI + Katalog, 16 × UI-only, artspezifische Pflegetexte | ✅ |
| Einstellungen (Sprache, Design Hell/Dunkel, Land, Benachrichtigungszeit, grünes Pflanzen-Theme) | ✅ |
| Foto: Wahl Kamera/Galerie, komprimiert (max. 1600 px / JPEG 82), Foto als Kartenhintergrund, „zuletzt gegossen" startet den Gießzyklus | ✅ |
| Export/Import der Pflanzen als JSON-Datei über die Einstellungen (Import führt zusammen) | ✅ |
| Einträge bearbeiten / entfernen, Land als Auswahl statt Freitext | ✅ |
| Standort pro Pflanze: drinnen / saisonal draußen / ganzjährig draußen, Licht- und Winterheizungs-Faktor, Klimatisierung pro Zimmer, Winterhärte-Hinweise (100 Arten, Länderband + USDA-Zone) | ✅ |
| Cloud-Sync braucht keine OAuth-Client-ID mehr (SAF-Ordner, eigener Snapshot pro Gerät plus gemeinsame `water-me-sync.json`) | ✅ |
| Deutsche Umlaute/ß im Katalog + Guard-Test gegen `ae`-Umschreibungen | ✅ |
| „Zuletzt gedüngt", überfällige Pflanzen rot, Düngen nur mit Intervall | ✅ |
| Minimalistische Kopfzeile: Lupe klappt die Suche (Name/Zimmer/Art) aus, Filter-Chip zeigt nur den aktiven Zimmer-/Fällig-Filter, Sortier-Pfeil mit aufklappbaren Optionen (2. Tipp kehrt die Reihenfolge um) | ✅ |
| Snooze-Button (⏰) nur bei fälligen Pflanzen: Fälligkeit um 1–10 Tage verschieben, ohne zu gießen | ✅ |
| Adaptives Intervall: nach drei Gießungen in dieselbe Richtung fragt die App, ob der Zyklus angepasst werden soll (kaufmännisch gerundet) | ✅ |
| letzte Gieß-/Düngedaten auch beim Bearbeiten korrigierbar, Kopfzeile `Gießen: N / Düngen: N`, blaue/braune Aktionsbuttons | ✅ |
| Düngen-Button erst 3 Tage vor Fälligkeit (Kopfzeilen-Zähler passend), frühes Düngen über Bearbeiten | ✅ |
| „Fehlende Pflanzen oder Bugs melden" öffnet die GitHub Issues | ✅ |
| Zurück/Abbrechen im Anlegen-Dialog fragt nach, bevor Eingaben verworfen werden | ✅ |
| Katalog-Übersetzungen für die 16 UI-only-Sprachen, weitere Arten, Play-Store-Listing | ⏳ offen |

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
water-me plant add --name "Monstera Ecke" --species monstera --room Wohnzimmer --tags groß,grün
water-me plant list
water-me plant show "Monstera"

# Standort pro Pflanze: drinnen (Default), saisonal draußen, ganzjährig draußen
# --light low|indirect|bright|direct (Default: Artvorschlag), --heated, --ac
water-me plant add --name Balkonmonstera --species monstera --location seasonal --light bright
water-me plant add --name "Küchenmonstera" --species monstera --ac --heated
water-me location "Balkonmonstera" year-round
water-me warnings
water-me climate DE
water-me climate US --zone 8     # US/CA/AU/CN/RU brauchen die USDA-Zone

# Gießen
water-me water "Monstera" --amount-ml 400 --method bottom --fertilized
water-me history "Monstera" --limit 10
water-me due --json

# Abweichung vom Plan prüfen / übernehmen (adaptives Intervall)
water-me trend
water-me trend "Monstera" --apply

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

# Echte Cloud-Anbieter (OAuth-Token aus der Plattform-App bzw. Env-Variable)
$env:WATER_ME_GOOGLE_TOKEN = "<access-token>"
water-me cloud sync --provider google-drive
water-me cloud list --provider dropbox
water-me cloud backup --provider onedrive
```

Standardmäßig landen lokale Backups in `./backups/`; mit `cloud configure
--path` wird der Ordner in den geräteeigenen Einstellungen gespeichert.
`cloud providers` zeigt, welche Tokens gesetzt sind.

## Arten-Katalog & automatische Pflegewerte

Beim Hinzufügen einer Pflanze schlägt die App **100 Arten** vor
(„Bogenhanf" / „Snake Plant", „Grünlilie" / „Spider Plant", „Monstera" …
inkl. Aliase in allen Sprachen) und füllt **Gieß- und
Düngeintervall, Wassermenge, Wasserqualität und Pflegehinweise** automatisch
aus. **Land** (Geräte-Locale, kein GPS) und **Monat** fließen ein: auf der
Südhalbkugel sind die Jahreszeiten invertiert, Hitze verkürzt das Intervall.
Jede Pflanze hat ein **eigenes 4-Jahreszeiten-Profil** (Frühling/Sommer/
Herbst/Winter) und ein stabiles **Basisintervall**; das effektive Intervall
wird bei App-Start, Monatswechsel und **Landeswechsel** automatisch neu
berechnet (Schema-v2-Migration für Bestandsdaten). Alle Werte bleiben
editierbar. **Umtopfen** steckt als Hinweis in den Pflegehinweisen (kein
eigenes Erinnerungs-Feature). Das eigene Pflanzenfoto wird **direkt beim
Anlegen** aufgenommen — wahlweise mit der **Kamera** oder **aus der Galerie**
(`TakePicture`/`GetContent` + `FileProvider`), nicht erst danach. Vor dem
Speichern verkleinert `PhotoStore` jedes Foto auf max. 1600 px und
komprimiert es als JPEG (Qualität 82, EXIF-Drehung angewendet). Ein optionales
Datum **„Zuletzt gegossen"** erzeugt beim Anlegen ein append-only
`WateringEvent`, sodass die Pflanze sofort im richtigen Zyklus startet statt
sofort fällig zu sein. Jede Pflanze hat außerdem einen **Standort** — drinnen,
**saisonal draußen** (Sommer draußen, Winter drinnen) oder **ganzjährig
draußen** —, ihr **Licht** (`LightLevel`: Schatten bis volle Sonne; draußen
trocknet der Topf in der Sonne schneller aus, drinnen ist es Pflegeinfo) und
zwei Häkchen: **Klimatisierung** (nur drinnen im Sommer: der Hitze-Term
entfällt) und **im Winter geheizt** (drinnen bzw. saisonal draußen: trockene
Heizungsluft verkürzt das Winterintervall). Im Sommer trocknet ein Topf
draußen schneller aus (×0,85), ganzjährig draußen verlangt der Winter ein
Vielfaches des Zimmer-Intervalls (×2,20 Winterruhe). Das **Land** wird in den
Einstellungen aus einer Liste gewählt (kein Freitext), weil es Hemisphäre und
Klimazone bestimmt. Für **US, CA, AU, CN, RU** fragt die App zusätzlich die
**USDA-Winterhärtezone** (3–12) ab, weil ein Landwert dort nichts aussagt.

Ganzjährig draußen stehende Pflanzen prüft die App gegen die **Winterhärte der
Art** (RHS-Skala/USDA-Zonen, alle 100 Profile) und gegen das Länderband. Bei
Frostgefahr, bei Jungpflanzen und bei fehlender Zone erscheint ein **Hinweis** —
nie eine Sperre: „Trotzdem draußen lassen" ist immer möglich, denn ein
geschützter Innenhof schlägt jede Länder-Tabelle. Ohne Zone wird bewusst nicht
geraten.

Deutsche Anzeigetexte verwenden konsequent **ä/ö/ü/ß** (nicht `ae/oe/ue/ss`).
`crates/water-me-core/tests/display_text.rs` prüft das samt
`fixtures/german-transliterations.txt` und stellt zusätzlich sicher, dass die
anderen Sprachdateien ihre Diakritika behalten.

Die Datenbasis mit Quellen steht in
[`docs/PLANT_CARE_RESEARCH.md`](docs/PLANT_CARE_RESEARCH.md) — u.a. RHS,
NYBG, Iowa State, Clemson, Wisconsin/Colorado Extension. Wichtigste
Erkenntnis: Bogenhanf (*Dracaena trifasciata*), Grünlilie und Einblatt sind
**fluoridempfindlich** und brauchen destilliertes Wasser / Regenwasser.

## Mehrsprachigkeit

Die App ist **in 22 Sprachen (23 Locale-Tags)** bedienbar, in zwei
dokumentierten Stufen (`tl` und `fil` sind zwei Tags für Tagalog/Filipino):

| Stufe | Sprachen | UI | Katalog |
|---|---|---|---|
| **Voll** | DE (Standard), EN, FR, ES, ZH (vereinfacht), TL/Filipino | ✅ | ✅ 100 Artnamen + artspezifische Pflegetexte |
| **UI-only** | IT, NL, PT, PT-BR, SV, RU, PL, UK, CS, TR, JA, KO, AR, HI, ID, VI | ✅ | Katalog auf **Englisch** |

Die Sprache folgt der Geräte- bzw. App-Sprache (ab Android 13 über
`res/xml/locales_config.xml` in den Systemeinstellungen wählbar); unbekannte
Sprachen fallen auf Deutsch zurück. `fr-CA`, `es-419`, `zh-Hans`, `fil-PH`,
`pt-BR` usw. werden automatisch auf ihre Hauptsprache bzw. ihren Tag abgebildet.
Die **UI-only-Stufe ist bewusst gemischtsprachig**: Bedienelemente sind
übersetzt, die Pflegetexte kommen aus dem englischen Katalog.

- **Android-UI**: alle 46 Texte in `values/` (DE, zugleich Fallback) sowie
  `values-{en,fr,es,zh,tl}/`, `values-b+fil/` und 16 weiteren `values-xx/`.
- **Katalog**: `catalog.rs` bleibt die kanonische, recherchierte Datenquelle
  auf Deutsch. Alle Übersetzungen sind **reine Textschichten ohne eigene
  Pflegewerte**:
  - `catalog/en.rs` — vollständige artspezifische EN-Texte für alle 100 Arten.
  - `catalog/tier2.rs` — FR/ES/ZH/TL: je 100 lokalisierte Artnamen plus
    14 übersetzte Wachstumsform-Texte als Basis (`catalog/forms.rs`).
  - `catalog/species_{fr,es,zh,tl}.rs` — **artspezifische Pflegehinweise und
    Symptome** für die 25 recherchierten + 12 Sonderarten; die übrigen
    Einträge nutzen die Wachstumsform-Texte. Wo kein etablierter Trivialname
    existiert, wird der botanische Name verwendet.
- **FFI**: `configureLanguage(code)` setzt die Sprache pro `WaterMeApp` und
  meldet `language`, `catalogue_language`, `supported` (6) und `ui_only` (16)
  zurück. `speciesCatalog`, `speciesSuggest`, Autofill und Fehlermeldungen
  liefern lokalisierten Text; für UI-only-Sprachen sind Katalog **und**
  Fehlermeldungen englisch. `suggest_in` akzeptiert in jeder Fremdsprache auch
  die deutschen und englischen Suchbegriffe. Das JSON-Schema und alle
  Zahlenwerte bleiben identisch; das DB-Schema ändert sich nicht.
- **Bestandspflanzen**: Autofill-Texte (`care_notes`, `species_display`)
  werden beim Anlegen in der damaligen Sprache als überschreibbare
  Nutzerdaten kopiert. Ein späterer Sprachwechsel schreibt sie nicht um.

Die CLI bleibt bewusst deutsch (siehe `AGENTS.md`). Eine weitere **volle**
Sprache bedeutet: ein `values-xx/`, eine Spalte in `tier2::NAMES`, einen
`*_FORMS`-Block, eine `species_xx.rs`, ein `Language`-Variant und einen
`locales_config`-Eintrag. Eine weitere **UI-only**-Sprache braucht nur ein
`values-xx/`, einen `UI_ONLY`-Eintrag und `locales_config` — keine Änderung
an den Pflegedaten.

## Architektur

```
crates/
├── water-me-core/     # Bibliothek: kein UI, kein Async, keine Netzwerk-/OS-Abhängigkeit
│   ├── model.rs       # Pflanzen, Gießpläne, Events, Settings
│   ├── catalog.rs     # 100 Pflegeprofile, Klima, Sprache/Lokalisierung
│   │   ├── en.rs      # vollständige EN-Texte (nur Texte)
│   │   ├── tier2.rs   # FR/ES/ZH/TL: Namen + 14 Wachstumsform-Texte
│   │   ├── forms.rs   # Wachstumsform je Art
│   │   └── species_fr.rs, species_es.rs, species_zh.rs, species_tl.rs
│   │                 # artspezifische Pflegetexte (37 Arten, nur Texte)
│   ├── store.rs       # SQLite (rusqlite, bundled) + Fälligkeitsberechnung
│   ├── backup.rs       # portables JSON-Bundle + deterministische Merge-Policy
│   ├── cloud.rs       # CloudProvider/HttpTransport-Traits, Registry, lokaler Provider
│   ├── remote.rs       # echte REST-Provider: Drive, Dropbox, OneDrive
│   └── sync.rs        # backup / restore / zwei-Wege-Sync + Retention
├── water-me-http/      # UreqTransport (synchron, rustls) — einzige HTTP-Abhängigkeit
├── water-me-oauth/     # OAuth 2.0 PKCE: Verifier/Challenge, Token-Exchange, Refresh
├── water-me-ffi/       # UniFFI-Fassade (JSON-API) → cdylib/staticlib für Android
└── water-me-cli/       # clap-Frontend für den Kern
```

Ausführlich: **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** — inklusive
Android-Bindung, Schema-Versionierung und Anleitung für neue Cloud-Anbieter.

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
| Lokaler Ordner | `local` | ✅ Referenzimplementierung, vollständig |
| Google Drive | `google-drive` | ✅ `files.list` / Multipart-Upload / `alt=media` / delete |
| Dropbox | `dropbox` | ✅ `files/list_folder` / upload / download / delete_v2 |
| OneDrive | `onedrive` | ✅ Microsoft Graph `approot` (PUT / GET / DELETE) |
| WebDAV | `webdav` | ✅ PROPFIND (`Depth: 1`), MKCOL, PUT / GET / DELETE, Basic-Auth |
| S3 / kompatibel | `s3` | ✅ AWS SigV4 (HMAC-SHA256), `ListObjectsV2`, PUT / GET / DELETE |

Alle Provider laufen über denselben injizierbaren `HttpTransport` und sind
damit offline testbar; `SyncEngine` bleibt unverändert.

### E2E-Verschlüsselung

Mit `WATER_ME_BACKUP_KEY` (64 Hex-Zeichen = 256 Bit) werden **alle
Cloud-Uploads** vor dem Verlassen des Geräts mit **AES-256-GCM** verschlüsselt:
`crate::crypto::BackupCipher` erzeugt pro Upload eine frische 12-Byte-Nonce,
`EncryptedCloudProvider` dekoriert den Provider transparent. Envelope:
`WATERME1` ‖ Nonce ‖ Ciphertext+Tag. Falscher Schlüssel oder Manipulation
führen zu einem klaren Fehler. Alte unverschlüsselte Backups bleiben lesbar,
neue Uploads sind immer verschlüsselt. Der Schlüssel wird **nie** in DB,
Backup oder Repo gespeichert (auf Android: Keystore). Lokale Ordner-Backups
bleiben absichtlich im Klartext.

### Authentifizierung

**OAuth 2.0 PKCE ist in Rust implementiert** (`crates/water-me-oauth`, über
FFI exportiert): `oauthBegin` erzeugt Verifier/Challenge (S256) und die
Authorization-URL, `oauthExchangeCode` tauscht den Code gegen Tokens,
`oauthRefresh` erneuert abgelaufene Tokens. Die App muss nur den Browser-Teil
(Chrome Custom Tabs), den Deep-Link und den
verschlüsselten Token-Speicher (Android Keystore) übernehmen — **Public
Clients ohne Client Secret**.

Die Provider erwarten einen **Bearer-Token**, der zur Laufzeit injiziert wird.
Tokens werden **nicht** in der Datenbank, in Backups oder im Repo gespeichert
(`CloudCredentials` ist flüchtig). Für die CLI:

| Variable | Anbieter | Empfohlene Scopes |
|---|---|---|
| `WATER_ME_GOOGLE_TOKEN` | Google Drive | `drive.appdata`, `drive.file` |
| `WATER_ME_DROPBOX_TOKEN` | Dropbox | `files.content.write`, `files.content.read` |
| `WATER_ME_ONEDRIVE_TOKEN` | OneDrive | `Files.ReadWrite.AppFolder` |
| `WATER_ME_WEBDAV_URL` (+ `_USER`, `_PASSWORD`) | WebDAV | Collection-URL |
| `WATER_ME_S3_BUCKET`, `_ACCESS_KEY`, `_SECRET_KEY` (optional `_ENDPOINT`, `_REGION`) | S3 | Bucket + Keys |
| `WATER_ME_BACKUP_KEY` | alle Cloud-Provider | 64 Hex-Zeichen, E2E-Verschlüsselung |

Fehlen Credentials, scheitert der Aufruf mit einer klaren
`ProviderNotConfigured`-Meldung statt still zu „syncen". Die komplette
REST-Logik (inkl. SigV4 und XML-Parsing) ist mit einem `FakeTransport`
offline getestet — bisher **nicht gegen Live-APIs** (dafür eigene Tokens
nötig, s. Punkt 2 der Roadmap).

Jeder weitere Anbieter ist **ein** `impl CloudProvider` (auf Basis des
`HttpTransport`-Traits) plus ein `ProviderKind`-Variant — die Sync-Engine
bleibt unverändert.

## Android-Bindings (UniFFI)

`crates/water-me-ffi` stellt **ein** Objekt `WaterMeApp` für Kotlin
bereit. Bewusst geben alle Methoden **JSON-Strings** zurück und nehmen nur
Primitive — das vermeidet Typ-Mapping für `chrono`/`uuid`/Enums und hält die
Grenze stabil.

```powershell
# Bindings neu generieren (nach Änderungen am Rust-Interface)
./scripts/generate-bindings.ps1
```

| Artefakt | Pfad |
|---|---|
| Kotlin-Binding (JNA, Package `uniffi.water_me_ffi`) | `bindings/kotlin/uniffi/water_me_ffi/water_me_ffi.kt` |
| Android-Integration & Build-Kommandos | [`mobile/README.md`](mobile/README.md) |
| Kotlin-Beispiel (`WaterMeRepository`, JVM-Demo) | [`mobile/kotlin/`](mobile/kotlin/README.md) |
| Android-App (Gradle, Compose, OAuth, WorkManager) | [`mobile/android/`](mobile/android/README.md) |

Zusätzlich zu `WaterMeApp` sind drei OAuth-Funktionen exportiert:
`oauthBegin`, `oauthExchangeCode`, `oauthRefresh`. Der Token wird zur Laufzeit
an `sync(provider, token)` übergeben, nicht gespeichert. Alle Methoden sind
**blocking** → auf Android immer auf einem Hintergrund-Thread aufrufen.

Das Android-Projekt baut erfolgreich ein Debug-APK (~29 MB); die Rust-
und FFI-Seite ist vollständig getestet. `configureLanguage(code)` setzt die
Sprache für Katalogtexte (siehe „Mehrsprachigkeit").

## Android-Toolchain (projektlokal)

Alle Tools liegen in **`.android-tools/`** (gitignoriert, ~3 GB) — nichts wird
systemweit auf `C:\` installiert. Einmalig einrichten:

```powershell
./scripts/setup-android.ps1       # JDK 17, SDK/NDK, Gradle, cargo-ndk, Rust-Targets
. ./scripts/android-env.ps1        # Umgebung in die aktuelle Shell laden
./scripts/build-android.ps1        # baut libwater_me_ffi.so für alle ABIs
./scripts/build-android-app.ps1    # baut das Debug-APK
```

| Komponente | Version | Pfad |
|---|---|---|
| Eclipse Temurin JDK | 17.0.21.1 | `.android-tools/jdk/` |
| Android SDK | Platform 36, Build-Tools 36.0.0, Platform-Tools 37.0.3 | `.android-tools/sdk/` |
| Android NDK | r27 (27.0.12077973) | `.android-tools/sdk/ndk/` |
| Gradle | 8.11.1 | `.android-tools/gradle/` |
| cargo-ndk | 4.1.2 | `.android-tools/cargo/bin/` |
| Rust-Android-Targets | `aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android` | globaler rustup-Home |

Caches (`GRADLE_USER_HOME`, `ANDROID_USER_HOME`, `CARGO_HOME` für den
cargo-ndk-Install) zeigen ebenfalls ins Projektverzeichnis. **Einzige
Ausnahme auf `C:\`:** die drei Rust-`rust-std`-Komponenten (~90 MB) im
vorhandenen rustup-Home — `rustc` selbst zu duplizieren wäre
unverhältnismäßig. Bereits vorhandene `C:\Users\User\.android` / `.gradle`
stammen von früheren Installationen und wurden nicht angefasst.

Der Cross-Build ist **verifiziert**: `libwater_me_ffi.so` (arm64-v8a, 6,2 MB)
landet unter `mobile/android/app/src/main/jniLibs/`. Details:
[`mobile/android/README.md`](mobile/android/README.md).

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
