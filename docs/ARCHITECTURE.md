# Architektur

## Zielbild

```
        ┌──────────────────────────────┐
        │ Android (Kotlin / Compose)   │
        │  • OAuth (Drive, Dropbox…)   │
        │  • WorkManager / Notify     │
        │  • UniFFI-Bindings + JNA     │
        └──────────────┬───────────────┘
                       │  UniFFI / FFI
                       ▼
             ┌────────────────────────┐
             │    water-me-core       │  ← dieses Repo, heute
             │  model/store/backup/   │
             │  cloud/sync            │
             └───────────┬────────────┘
                         ▼
             ┌────────────────────────┐
             │  SQLite (bundled)      │
             │  + BackupBundle JSON   │
             └────────────────────────┘
```

`water-me-core` hat bewusst **kein UI, keinen Async-Runtime, keine
plattformspezifischen Abhängigkeiten**. Das hält die Bibliothek für Android
(NDK) cross-kompilierbar und über eine dünne FFI-Schicht
(z.B. [UniFFI](https://mozilla.github.io/uniffi-rs/)) anbindbar. Die
`water-me`-CLI ist nur der erste Consument und gleichzeitig Integrations-test.

## Schichten

| Modul | Verantwortung | Abhängigkeiten |
|---|---|---|
| `model` | Domänentypen, Gießplan-/Fälligkeitslogik, Special-Care-Typen, Seed-Artenkatalog | serde, chrono, uuid |
| `catalog` | 201 Pflegeprofile (75 mit eigenen artspezifischen DE/EN-Texten, 126 wachstumsform-abgeleitet; inkl. 37 neuer recherchierter Arten aus #16), Toxizitätsfeld `Toxicity` pro Art mit lokalisierten Labels/Hinweisen, Special-Care-Aufgabenvorlagen (`special.rs`), Vorschläge, Klima (Land/Monat/Hemisphäre/`PlantClimate` aus **Standort**, **Licht** und **Winterheizung**), `hardiness.rs` (Winterhärte-Bänder für alle 201 Arten + Länder-/USDA-Zonen), `Language`/`localized()` + Übersetzungsschichten (`en.rs`, `tier2.rs`, `forms.rs`, `species_*.rs`) für 6 volle Sprachen + 16 UI-only | — |
| `store` | SQLite-Persistenz, Suchen, Fälligkeitsliste, Settings, Pflanzenprofil (`set_plant_profile`: Standort, Licht, A/C, Heizung), Special Care (`special_care_due`, `complete_special_care`, `snooze_special_care`, Aufgaben-CRUD), Tagebuch-Fotos (`add/remove/set_diary_profile_photo`) | rusqlite (bundled) |
| `diary` | Pflanzentagebuch: Timeline aus allen Special-Care- und den letzten 5 Gießereignissen plus Foto-Einträgen, in der Sprache der Pflanze (DE/EN/FR/ES/ZH/TL, UI-only: EN), Fotoliste (Profilfoto zuerst, max. 10) | serde, chrono |
| `collection` | Sammlungs-Statistik und CSV-Export der aktiven Pflanzen (UTF-8-BOM, Semikolon, Dezimalkomma) für Zusatzfelder, Statistik und Tabellenprogramme (#20) | serde_json, chrono |
| `watering` | Gießmengen- und Gießart-Empfehlung aus Art-Standardmenge, Topfvolumen (Durchmesser/Höhe), Topfmaterial, Drainage und Substrat; Staunässe-Risiko + lokalisierte Hinweise (DE/EN/FR/ES/ZH/TL, UI-only: EN) | serde |
| `symptom` | Offline-Symptom-Ratgeber: 16 Probleme mit Erkennungsmerkmalen, Ursachen, Sofortmaßnahmen, Vorbeugung und Disclaimer; DE kanonisch + EN/FR/ES/ZH/TL (UI-only: EN) | serde |
| `trend` | Adaptives Intervall: Gießabstände mit dem Plan vergleichen, Vorschlag kaufmännisch runden, proportional auf die Basis umrechnen | — |
| `warnings` | Frost-Hinweise für ganzjährig draußen stehende Pflanzen (`FrostRisk`, `JuvenileRisk`, `ZoneMissing`) | — |
| `backup` | portables `BackupBundle`, Validierung, Merge-Policy | serde_json |
| `cloud` | `CloudProvider`/`HttpTransport`-Traits, Registry, `LocalFolderProvider`, `CloudCredentials` | std::fs |
| `remote` | 6 REST-Provider: Drive, Dropbox, OneDrive, WebDAV, S3 (SigV4) | `HttpTransport` (injiziert) |
| `crypto` | AES-256-GCM E2E-Verschlüsselung + Provider-Dekorator | aes-gcm |
| `sync` | Orchestrierung: backup / restore / sync / Retention | backup + cloud |
| `water-me-http` | `UreqTransport`: synchrones HTTP über rustls | ureq (einzige Netzwerk-Abhängigkeit) |
| `water-me-oauth` | OAuth 2.0 PKCE: Verifier/Challenge, Authorization-URL, Token-Exchange, Refresh | sha2, base64, `HttpTransport` |
| `water-me-ffi` | UniFFI-Fassade (`WaterMeApp` + OAuth-Funktionen), erzeugt `cdylib`/`staticlib` | core + http + oauth + uniffi |
| CLI | clap-Frontend, Mensch-Ausgabe | core + http + anyhow |

### Design-Entscheidungen

- **JSON-Spalten in SQLite.** Modelländerungen brauchen keine
  `ALTER TABLE`-Migrationen; `Store::migrate` enthält nur die
  Versionsnummer und einen Platz für geordnete Migrationen. Indizes liegen auf
  den Extraktionsspalten (`updated_at`, `archived`, `plant_id`, `occurred_at`).
  `json_extract` stammt aus dem bundled SQLite.
- **`Connection`-Methoden nutzen `&self`.** Der Store ist damit ohne
  `&mut`-Plumbings und ohne Mutex von FFI/Callbacks nutzbar.
- **Synchroner `CloudProvider`-Trait + injizierbares `HttpTransport`.** OAuth
  und TLS gehören in die Plattform bzw. den separaten `water-me-http`-Crate;
  die App ruft Sync auf einem Hintergrund-Thread auf und injiziert Tokens via
  `CloudCredentials`. Der Kern enthält die komplette REST-Logik (URLs, Header,
  JSON, Fehlerbehandlung), aber keinen HTTP-Client — deshalb sind alle
  Provider mit einem `FakeTransport` ohne Netzwerk testbar. Kein Token wird
  im Core, in der Datenbank, in Backups oder im Repo gespeichert.
- **`HttpTransport` ist bewusst minimal** (`HttpRequest` → `HttpResponse`
  inkl. Status). Ein Provider prüft `is_success()` selbst und erzeugt
  anbieterspezifische Fehler; non-2xx wird also nicht vom Transport
  verschluckt. Für mobile Plattformen kann später ein nativer Transport
  (OkHttp / URLSession) denselben Trait implementieren.
- **Events sind append-only**, Pflanzen/Arten LWW über `updated_at`. Das macht
  Sync idempotent und offline-fähig; Konflikte werden gemeldet statt
  geschluckt.
- **Standort gehört in die Pflanze, nicht in die Einstellungen.** Ein Haushalt
  hat Balkonpflanzen, Zimmerpflanzen und eine Kübelpflanze im Treppenhaus —
  eine globale „ist klimatisiert"-Flagge konnte das nie abbilden. Deshalb
  `Plant.location` + `Plant.air_conditioned`; die Saisonfaktoren liegen aus
  demselben Grund pro Pflanze in `WateringSchedule`, nicht im Katalog.
  `Climate::heat_amplitude_at(month)` rechnet den Standort pro Monat, damit
  `OutdoorSeasonal` im Winter automatisch das Indoor-Profil bekommt.
- **Licht und Heizung sind Pflanzenprofil, keine neuen Felder für alles.**
  `Plant.light` (`LightLevel`) existierte schon; draußen ist es der
  Verdunstungsfaktor (`catalog::light_factor_for`), drinnen bleibt es Info.
  Für die trockene Heizungsluft im Winter gibt es `Plant.heated_in_winter`
  (nur `Indoor`/`OutdoorSeasonal`), weil die Klimaanlage den Sommer und die
  Heizung den Winter betrifft. `PlantClimate` bündelt Standort, Licht und
  Heizung; `Climate::for_plant` nimmt es als einen Parameter.
- **Winterhärte ist eine Warntabelle, keine Pflegelogik.** `hardiness.rs` und
  `warnings.rs` hängen an keiner Gießformel; sie liefern nur Zahlen und einen
  Hinweis. Fehlt die Zone, wird **nicht** geraten (`ZoneMissing` statt einer
  erfundenen Temperatur) — die App fragt sie einmalig ab.
- **Fotoausschnitt und Detailansicht liegen bei der Pflanze bzw. im UI.**
  `Plant.photo_focus_x`/`photo_focus_y` (0..1, Default 0,5, `serde(default)`)
  wandern als optionale Felder in `NewPlant`/`PlantChanges` (Record-Felder,
  kein zusätzliches FFI-Argument) und werden in Rust auf 0..1 geklemmt; ein
  DB-Schema-Schritt ist nicht nötig, alte Backups bleiben lesbar. Die
  Detailansicht (`PlantDetailDialog.kt`) ist rein lesend und öffnet den
  bestehenden Bearbeiten-Dialog; Zimmer-Vorschläge werden in Kotlin aus den
  vorhandenen Pflanzen abgeleitet.
- **Symptom-Ratgeber ist kuratierte Offline-Hilfe, keine Diagnose.**
  `crates/water-me-core/src/symptom/` hält 16 qualitative Einträge mit
  stabilen IDs; nur Text ist lokalisiert (DE kanonisch, EN/FR/ES/ZH/TL,
  UI-only → EN), es gibt keine neuen Pflegezahlen. `symptom_guide` liefert
  den Ratgeber in der mit `configure_language` gesetzten Sprache; die App
  rendert ihn in `SymptomGuideDialog.kt` (Einstieg aus der Detailansicht),
  ohne Netzwerk und mit ausdrücklichem Disclaimer.
- **Special Care ist eine Aufgabe, kein neuer Gießzyklus.** Düngen,
  Blätter abwischen, Besprühen, Drehen, Rückschnitt, Schädlingskontrolle,
  Umtopfen und eigene Aufgaben liegen als `SpecialCareTask` an der Pflanze. Erledigungen
  sind append-only `WateringEvent`s mit `special_care_task_id`/`special_care_kind`
  (und `fertilized = false` für alles außer Düngen); `WateringEvent::is_watering()`
  schließt sie aus, damit Gieß- und Düngetakt unverändert bleiben. Düngen
  bleibt als virtuelle Aufgabe `"fertilize"` aus dem bestehenden Düngetakt
  erhalten. Aufgaben-Intervalle sind Vorschlags-Erinnerungen mit eigenen
  Saisonfaktoren (`Plant.special_care_tasks`, `catalog/special.rs`), keine
  Pflegepflicht; `Settings.special_care_enabled` erlaubt den reinen
  Gießmodus, ohne Daten zu löschen. Schema v5 verteilt die Vorlagen einmalig
  an Bestandspflanzen (deterministische IDs, `updated_at` bleibt unberührt).
- **Pflanzentagebuch ist eine Ansicht plus lokale Fotoreferenzen.** Pflege-
  ereignisse bleiben die bestehenden append-only `WateringEvent`s; `diary.rs`
  erzeugt daraus (alle Special-Care-Ereignisse, letzte 5 echte Gießungen,
  Foto-Hinzufügungen) lokalisierte Sätze aus Sicht der Pflanze. Synthetische
  Basis-Ereignisse (`WateringEvent.seeded`, gesetzt von `plant_add` für
  fehlende explizite Daten und von der v5-Migration) halten nur den Zyklus
  am Laufen und werden im Tagebuch ausgeblendet; Alt-Seeds ohne Flag erkennt
  der Kern an deterministischen IDs bzw. am Anlegezeitpunkt. Zusätzliche
  Fotos liegen als `Plant.diary_photos` (stabile ID, geräte-lokaler Pfad,
  `added_at`) neben dem bisherigen Profilfoto `Plant.photo_path`, das in der
  Galerie zuerst erscheint; max. 10 sichtbare Fotos pro Pflanze. Löschen
  setzt `Plant::touch()` (LWW), das Profilfoto nur nach Bestätigung.
  `Settings.diary_enabled` ist standardmäßig aus (Speicher-/Bandbreiten-
  Hinweis in den Einstellungen) und bleibt wie alle Geräteeinstellungen aus
  dem Backup heraus. `FolderSync.kt` behandelt `diary_photos[].path` wie
  `photo_path` (inhaltsadressierte Namen im Sync-Ordner), damit Fotos nur
  nach ausdrücklicher Synchronisation das Gerät verlassen.
- **Geräteeinstellungen werden nie exportiert** (Geräte-ID, Backup-Pfad,
  Tokens, letzter Sync).

## Datenbankschema (v8)

```
meta(key PK, value)                  -- schema_version, sequence
settings(key PK, value)               -- JSON-Settings, Zeile 'app'
plants(id PK, updated_at, archived, data JSON)
events(id PK, plant_id, occurred_at, data JSON)   -- idx_events_plant_time
species(key PK, updated_at, data JSON)
```

Das Schema selbst bleibt bei v1 — die Version zählt nur die
JSON-Migrationen. v2 ergänzte fehlende `seasonal_factors`, v3 hebt pro Pflanze
`Plant.location` (`indoor` / `outdoor_seasonal` / `outdoor_year_round`) und
`Plant.air_conditioned` an, plus `Settings.usda_zone`. Das alte globale
`Settings.air_conditioned` wird dabei **einmal** auf die bestehenden Pflanzen
kopiert und bleibt danach als totes Legacy-Feld stehen, damit ältere Backups
weiter durch `BackupBundle::validate` gehen. v4 füllt `Plant.light` einmalig
aus der Art (vorher nie gesetzt), ergänzt `Plant.heated_in_winter` (Default
`false`) und berechnet das gespeicherte Saisonprofil neu; ganzjährig draußen
stehende Pflanzen verlieren A/C und Heizung. v5 legt vorhandenen Pflanzen mit
bekannter Art die Special-Care-Aufgaben aus dem Katalog an und startet ihren
Zyklus mit deterministischen Seed-Events; Gieß-/Dünge-Daten bleiben
unangetastet, `updated_at` bleibt unberührt. v6 ergänzt
`Plant.diary_photos` (zusätzliche Tagebuchfotos; das bisherige Einzelfoto
bleibt als `photo_path` das Profilfoto und erscheint im Tagebuch zuerst) und
bereinigt leere/doppelte Foto-IDs ohne `updated_at`-Änderung. v7 ergänzt
optionale Topfdaten (`pot_height_cm`, `pot_material`, `drainage`,
`substrate`; bestehendes `pot_size_cm` bleibt der Durchmesser) und
normalisiert ungültige Legacy-Durchmesser ohne `updated_at`-Änderung. v8
repariert fehlende Seed-Baseline-Events für Katalog-Special-Care-Aufgaben
(`default:*`) und konfigurierte Düngezyklen (`repair_missing_care_baselines`,
deterministische IDs, `seeded = true`); sonst zeigen Pflanzen mit
importierten Aufgaben ohne Events sofort alle Aufgaben als fällig. Der
gleiche Repair läuft nach jedem `import_bundle`.
`Settings.care_pause_until` (Urlaubsmodus), `Settings.special_care_enabled`
(Spezialpflege an/aus), `Settings.diary_enabled` (Pflanzentagebuch,
Default `false`) und `Settings.extra_fields_enabled` (Zusatzfelder/Statistik,
Default `false`) sind `serde(default)`-JSON-Felder und bleiben wie alle
Geräteeinstellungen aus dem Backup heraus. Die optionalen Sammlungsfelder am
`Plant` (`location_detail`, `barcode`, `price`, `acquired_on`, `tags`,
`notes`) sind ebenfalls `serde(default)`-JSON und brauchen keinen
Schema-Schritt; `Plant::touch()` beim Update sorgt für LWW/Sync.

Bei Schemaänderungen: `store::SCHEMA_VERSION` erhöhen und in
`Store::migrate` einen geordneten Migrationsschritt ergänzen.

## Backup-Format

`BackupBundle` (`format = "water-me/backup"`, `schema_version = 1`) enthält
`exported_at`, `device_id`, `sequence`, `app_version`, `plants`, `events`,
`species`. `BackupBundle::validate` lehnt unbekannte Formate und **neuere**
Schema-Versionen ab (kein stiller Datenverlust durch alte App-Versionen).

Dateinamen: `water-me-<YYYYMMDDTHHMMSSZ>-<sequence>.json`. Durch den
sortierbaren Präfix ist `list_backups()` (absteigend) = neuste zuerst.
`SyncEngine` behält die letzten 10 Snapshots.

## Neuen Cloud-Anbieter hinzufügen

1. `ProviderKind` um ein Variant ergänzen (`id()`, `display_name()`,
   `is_available()`, `requires_token()`, `token_env_var()`).
2. Einen Typ in `remote.rs` mit `impl CloudProvider` schreiben
   (`list_backups`, `upload`, `download`, `delete`) — ausschließlich über
   `HttpTransport::send` und `require_success`.
3. `CloudCredentials` um das Token-Feld erweitern und den Anbieter in
   `create_provider` registrieren.
4. Tests mit `remote::tests::FakeTransport`: mindestens Request-Shape
   (Methode, URL, Header, Body) und JSON-Antwort-Parsing prüfen — ohne
   Netzwerk.

Referenzimplementierungen: `GoogleDriveProvider` (Multipart-Upload),
`DropboxProvider` (`Dropbox-API-Arg`-Header), `OneDriveProvider`
(Microsoft Graph `approot`). Endpunkt-Konstanten für Drive liegen in
`cloud::google_drive` (`API_BASE`, `UPLOAD_BASE`, `OAUTH_SCOPES`,
`LIST_FILES`, `UPLOAD_FILE`, `DOWNLOAD_FILE`, `DELETE_FILE`).

Der OAuth-PKCE-Flow (Browser, Deep-Link, Token-Store) bleibt für optionale
Authentifizierung verfügbar; die Android-App synchronisiert standardmäßig
ohne OAuth über einen SAF-Ordner (siehe unten).

## OAuth 2.0 PKCE

`water-me-oauth` enthält den plattformunabhängigen Teil des Flows vollständig
in Rust: 32 Zufallsbytes → base64url-Verifier, S256-Challenge, `state`,
Authorization-URL (inkl. anbieterspezifischer Parameter wie
`access_type=offline` / `token_access_type=offline`), Token-Exchange und
Refresh — jeweils über denselben injizierbaren `HttpTransport`, also offline
testbar. **Public Clients ohne Client Secret**; kein Token wird persistiert.

Die App übernimmt nur: System-Browser öffnen, `state` am Redirect prüfen,
Code zurückgeben, Token verschlüsselt im Android Keystore ablegen. Über die
FFI exportiert als `oauthBegin`, `oauthExchangeCode`, `oauthRefresh`;
Vorlagen unter `mobile/android/OAuthFlow.kt`.

## Weitere Cloud-Provider & E2E

`remote.rs` enthält sechs Provider. WebDAV nutzt `PROPFIND` (`Depth: 1`) mit
einem minimalen Multistatus-Parser (quick-xml; `local_name()` ignoriert
Namespace-Präfixe), `MKCOL` zum Anlegen der Collection sowie PUT/GET/DELETE
und optional Basic-Auth. S3-kompatible Dienste werden mit **AWS Signature V4**
signiert (HMAC-SHA256-Kette, kanonische Anfrage, `x-amz-date`,
`x-amz-content-sha256`); Objekte liegen unter `water-me/`, Listing über
`ListObjectsV2`. Beide nutzen denselben `HttpTransport` wie Drive/Dropbox/
OneDrive und sind damit offline testbar.

`crypto.rs` stellt `BackupCipher` (AES-256-GCM, frische 12-Byte-Nonce pro
Upload, Envelope `WATERME1` ‖ Nonce ‖ Ciphertext+Tag) und den Dekorator
`EncryptedCloudProvider` bereit. `create_provider` umhüllt damit jeden
Remote-Provider, sobald `WATER_ME_BACKUP_KEY` gesetzt ist — `SyncEngine`
bleibt unverändert. Alte Klartext-Snapshots bleiben lesbar, neue Uploads sind
immer verschlüsselt. Der Schlüssel wird nie persistiert.

## Android-Bindung

`water-me-ffi` ist eine **JSON-Fassade**: alle exportierten Methoden geben
`String` (JSON) zurück und nehmen nur `String`, `bool`, `u32`, `Option<…>`
sowie einfache `uniffi::Record`s aus diesen Typen (`NewPlant`, `PlantChanges`).
Damit müssen `DateTime<Utc>`, `Uuid` und die Domänen-Enums nicht über die
FFI-Grenze gemappt werden; Kotlin deserialisiert mit seinen eigenen
JSON-Tools. `WaterMeApp` hält den `Store` in einem `Mutex` und ist damit
thread-safe.

**Argumentlimit:** Jedes `String`/`Option<…>`-Argument ist ein 24-Byte-
`RustBuffer` by value und belegt auf AArch64 ein Argumentregister (x0 = Handle,
x7 = Status), also höchstens **6 Buffer-Argumente** pro Methode. Das libffi
in JNA (< 3.7.1) hat einen Slab-Bug bei vielen großen by-value-Structs
(libffi 3.7.1: „aarch64: Fix argument slab under-budget for large by-value
structs"); mehr Argumente führen zu korrupten Buffern (`RustBuffer length
exceeds capacity`). Breite Eingaben gehören daher in ein Record (`NewPlant`,
`PlantChanges`); der Test `ffi_shims_stay_within_eight_arguments` prüft die
generierten Bindings auf das Limit.

Die Bindings werden im **Library-Mode** aus der kompilierten `cdylib`
erzeugt (`scripts/generate-bindings.*`), sind eingecheckt und werden von den
Beispielprojekten unter `mobile/` konsumiert. Details: `mobile/README.md`.

## Android-Sync über SAF-Ordner

Die App braucht **keine OAuth-Client-ID**: `FolderSync.kt` wählt per
`OpenDocumentTree` einen Ordner in Google Drive, OneDrive, Nextcloud, lokal
oder einem beliebigen DocumentsProvider, merkt sich den persistierbaren
Read/Write-Grant (`KEY_SYNC_FOLDER_URI`). Ein Sync liest alle Snapshots im
Ordner, merged jede Datei per `backup_import` (Event-Deduplizierung über IDs,
Last-Write-Wins für Pflanzen, Konflikte werden gemeldet) und schreibt
`backup_export` auf zwei Wegen zurück (`SnapshotExchange.kt`):

- **eigene Datei** `water-me-sync-<id>.json` (stabile Installations-ID in
  `noBackupFilesDir/sync-device-id`), die kein anderes Gerät überschreibt;
- **gemeinsame Datei** `water-me-sync.json`, die auch Geräte erreicht, deren
  Provider die eigenen Dateien der anderen ausblendet (bei Google Drive
  beobachtet). Sie wird nur geschrieben, wenn das Gerät etwas beiträgt, und
  bei einer zwischenzeitlichen Änderung vorher erneut gemergt.

Gleichnamige Dateien (auf Drive erlaubt) werden alle gemergt. Bekannte
Dokument-IDs werden gemerkt, damit eine unvollständige Ordnerliste weder
Daten verbirgt noch Duplikate erzeugt; meldet der Provider `EXTRA_LOADING`,
wartet die App auf die frische Liste. Syncs werden prozessweit serialisiert
und `refresh_schedules` läuft nach dem Import. Top-Bar-„Verbinden" öffnet
den Picker, „Sync" gleicht sofort ab (Spinner, Snackbar mit Ergebnis), in den
Einstellungen lässt sich der Ordner wechseln oder trennen. Zusätzlich pullt
die App beim Start/Resume und synchronisiert nach lokalen Änderungen
(Gießen, Düngen, Anlegen/Bearbeiten, Snooze, Trend, Einstellungen)
gebündelt ~2 s später; Auto-Sync bleibt bei 0 Änderungen still und meldet
nur importierte Änderungen/Konflikte. `SyncWorker` nutzt denselben Ablauf
alle 6 h, solange ein Ordner verbunden ist. Der OAuth-Pfad in Core/FFI
bleibt für CLI/Desktop und optionale Authentifizierung erhalten; Android
zeigt keine Client-ID-Meldung mehr an.

**Fotos im SAF-Sync:** Über den Schalter „Fotos mitsynchronisieren“ in den
Einstellungen (SharedPreferences `KEY_SYNC_PHOTOS`, Default an) werden die
Pflanzenfotos mitgespiegelt. Weil `photo_path` im Pflanzendatensatz ein
geräte-lokaler absoluter Pfad ist, schreibt der Export ihn im Sync-JSON auf
einen relativen, inhaltsadressierten Namen `water-me-photo-<sha256-16>.jpg`
um und legt die Datei daneben im Sync-Ordner ab (vorhandene Hashes werden
übersprungen). Der Import löst diese Namen wieder in lokale Dateien unter
`filesDir/photos/` auf (fehlende Dateien werden heruntergeladen) und leert
geräte-lokale Pfade, deren Datei lokal fehlt. Ein vorhandener lokaler Pfad mit
passendem Inhalt bleibt erhalten (sonst würde jeder Sync wegen des
unterschiedlichen Dateinamens einen Scheinkonflikt mit gleichem Zeitstempel
melden); ein toter lokaler Pfad wird aus der synchronisierten Datei repariert.
Im Merge gelten außerdem `schedule.interval_days` (lokal abgeleitet),
`photo_path` (geräte-lokal), `diary_photos[].path` (geräte-lokal) und die von
Schema v5 ohne `updated_at`-Änderung geseedeten Standardaufgaben als
äquivalent. Bei gleichem `updated_at` übernimmt `import_bundle` den bereits
für dieses Gerät aufgelösten Fotopfad aus dem eingehenden Bundle, wenn der
lokale Pfad fehlt oder tot ist; ein gültiger lokaler Pfad bleibt erhalten.
So werden heruntergeladene Fotos auch nach einem früheren Import mit
veralteten/fehlenden Pfaden sichtbar, ohne einen Konflikt zu melden. Das
manuelle Backup-JSON bleibt unverändert bei Pfaden ohne Bilddaten.

## Mehrsprachigkeit

**23 Locale-Tags in zwei Stufen**: 6 volle Sprachen (`de` Default/kanonisch,
`en`, `fr`, `es`, `zh` vereinfacht, `tl`/`fil`) und 16 **UI-only**-Sprachen
(`it`, `nl`, `pt`, `pt-BR`, `sv`, `ru`, `pl`, `uk`, `cs`, `tr`, `ja`, `ko`,
`ar`, `hi`, `id`, `vi`). `Language::from_code` streift Region/Skript
(`zh-Hans`, `fr-CA`, `fil-PH` …), hält `pt-BR` als eigenen Tag und bildet
unbekannte Codes auf `de` ab. `Language::UiOnly(tag)` hat übersetzte
Android-UI, aber **englischen Katalog** (`localized()` zweigt auf die
EN-Texte ab) — eine bewusst gemischtsprachige, dokumentierte Stufe.

`localized()` tauscht ausschließlich **Textfelder** — Artname, Aliase,
`care_notes`, `health_signs`. Alle Zahlenwerte (Intervalle, Mengen,
Saisonfaktoren, Wasserqualität, Licht), das JSON-Schema und das DB-Schema
bleiben unverändert; die CLI bleibt deutsch.

Übersetzungsschichten (siehe `docs/PLANT_CARE_RESEARCH.md`):

- **`catalog/en.rs`** — vollständige artspezifische EN-Texte für alle
  201 Arten; die wachstumsform-abgeleiteten nutzen zusätzlich `en::form_text`.
- **`catalog/tier2.rs`** — FR/ES/ZH/TL: je 201 lokalisierte Artnamen und
  vier `*_FORMS`-Blöcke mit je 14 übersetzten Wachstumsform-Texten.
  **`catalog/species_{fr,es,zh,tl}.rs`** ergänzt artspezifische
  Pflegehinweise und Symptome für die 26 recherchierten + 12 Sonderarten
  sowie die 37 neuen recherchierten Arten aus #16;
  `catalog/forms.rs` + `growth_form()` geben allen übrigen Keys lokale
  Wachstumsform-Texte. Fehlt ein etablierter Name, wird der botanische Name
  verwendet (statt einen zu erfinden). `catalog/special.rs` liefert
  zusätzlich die lokalisierten Titel/Anleitungen der Special-Care-Aufgaben
  (UI-only: Englisch), während Intervalle/Saisonfaktoren sprachunabhängig
  im Kern bleiben.

`WaterMeApp` hält die Sprache in einem eigenen `Mutex` (Default `de`).
`configureLanguage(code)` ist ein reiner Setter ohne DB-I/O und wird von
`MainActivity` synchron vor dem ersten Composable-Aufruf gesetzt; er meldet
`language`, `catalogue_language`, `supported` (6) und `ui_only` (16) zurück.
Danach sind `speciesCatalog`, `speciesSuggest`, `plantAdd`-Autofill und die
`one_plant`-Fehlermeldungen lokalisiert (UI-only: englisch); `suggest_in`
akzeptiert in jeder Fremdsprache auch deutsche und englische Suchbegriffe.
Autofill-Texte werden beim Anlegen als überschreibbare Nutzerdaten in die
Pflanze kopiert — ein späterer Sprachwechsel verändert Bestandspflanzen nicht.

Android: `res/values/strings.xml` (DE, zugleich Fallback) sowie
`values-{en,fr,es,zh,tl}/`, `values-b+fil/` (3-Buchstaben-Code benötigt die
`b+`-Syntax) und 16 weitere `values-xx/` enthalten alle 347 UI-Texte.
Beim ersten Start erscheint ein vierseitiges Onboarding
(`OnboardingScreen.kt`) mit eigenen Vektor-Illustrationen; der Merker
`KEY_ONBOARDING_DONE` liegt in den `SharedPreferences`, und in den
Einstellungen lässt es sich erneut öffnen. Die Benachrichtigungs-Berechtigung
wird erst nach dem Onboarding abgefragt.
`res/xml/locales_config.xml` + `android:localeConfig` aktivieren die
App-Sprachen-Auswahl ab Android 13. Sprachneutrale Enum-Keys (`season`,
`water_quality`, `light`, `location`) aus dem FFI-JSON werden erst in
`AddPlantDialog.kt` über `R.string.*` übersetzt.

Eine weitere **volle** Sprache = ein `Language`-Variant, eine Spalte in
`tier2::NAMES`, ein `*_FORMS`-Block, eine `species_xx.rs`, ein `values-xx/`
und ein `locales_config`-Eintrag. Eine weitere **UI-only**-Sprache braucht nur
`values-xx/`, einen `Language::UI_ONLY`-Eintrag und `locales_config` — keine
Änderung an Pflegedaten.

## Offene Punkte (Roadmap)

- [x] Cloud-Sync ohne OAuth-Client-ID: SAF-Ordner-Picker (`FolderSync.kt`,
      `water-me-sync.json`, Merge + Rückschreiben, Hintergrund-Sync alle 6 h)
- [x] App-seitige OAuth-Verdrahtung (Browser, Deep-Link, verschlüsselter
      Token-Store) — `TokenStore.kt` + `MainActivity`-Deep-Link (optional)
- [x] Android-App mit UI, Notifications und Hintergrund-Sync
      (Debug-APK via `gradle assembleDebug` verifiziert, ~29 MB)
- [x] WebDAV (PROPFIND/MKCOL/PUT/GET/DELETE) und S3-kompatible Provider
      (AWS SigV4, `ListObjectsV2`) in `remote.rs`, offline getestet
- [x] E2E-Verschlüsselung der Cloud-Backups (AES-256-GCM, `crypto.rs`)
- [x] Konflikt-Anzeige + Quittierung in der Compose-UI
      (Merge-Policy behält lokal, kein stiller Datenverlust)
- [x] Release-Signing opt-in über Gradle-Properties / Env (Keystore gitignoriert)
- [x] Android-APK-Workflow (`.github/workflows/android.yml`) auf GitHub Actions
      verifiziert — grün, Artefakt `water-me-debug-apk`
- [ ] Live-Sync gegen echte Provider-APIs mit gültigen Tokens
- [x] Eigenes Pflanzenfoto direkt beim Hinzufügen (Kamera **oder** Galerie,
      `PhotoStore` komprimiert auf max. 1600 px / JPEG 82 inkl. EXIF-Drehung),
      Arten-Vorschläge, Autofill (Gießen/Düngen/Pflegehinweise), Land + Monat,
      Dünge-Erinnerung — siehe `docs/PLANT_CARE_RESEARCH.md`
- [x] Einstellungen (Sprache inkl. In-App-Wechsel, Design Hell/Dunkel/System,
      Land-Auswahl statt Freitext, Benachrichtigungen), grünes Pflanzen-Theme,
      „Zuletzt gegossen" als initiales `WateringEvent` beim Anlegen
- [x] Pflanzen bearbeiten (`plant_update`) / entfernen (`plant_remove`,
      Soft-Delete), OAuth-Platzhalter abgefangen,
      deutsche Umlaute/ß im Katalog + Guard-Test `display_text.rs`
- [x] „Zuletzt gedüngt" (`plant_seed_fertilization`, Dünge-Events zählen
      nicht als Gießen), `plant_schedule` für Fälligkeitsdaten, rote
      Überfällig-Markierung, Düngen-Button nur bei Intervall,
      Sofortfunktionen (Zimmer-Filter, „Nur fällige Pflanzen", Sortierung)
- [x] Letzte Gieß-/Düngedaten auch im Bearbeiten-Dialog korrigierbar
      (`plant_record_watering_at` + `plant_seed_fertilization`, append-only;
      `plant_schedule` liefert beide Daten zur Vorbefüllung), Kopfzeile
      `Gießen: N / Düngen: N` in allen 23 Sprachen, blaue Gieß- und braune
      Dünge-Buttons
- [x] Düngen-Button nur im Fenster `Store::FERTILIZER_LEAD_DAYS` (3 Tage) vor
      Fälligkeit bzw. bei Überfälligkeit; `plant_schedule` liefert
      `fertilizer_due_soon`, der Kopfzeilen-Zähler zählt genau diese Pflanzen.
      Frühes Düngen wird über den Bearbeiten-Dialog nachgetragen.
- [x] „Fehlende Pflanzen oder Bugs melden" in den Einstellungen öffnet per
      `ACTION_VIEW` die GitHub-Issues-Seite des Repos (in allen 23 Sprachen)
- [x] Filter-Chip „Nur fällige Pflanzen" (gleiche `due()`-Menge wie der
      Kopfzeilen-Zähler, kombinierbar mit dem Zimmer-Filter)
- [x] Einstellbare Benachrichtigungszeit (Default 09:00, `ReminderAlarm`
      über `AlarmManager.setAndAllowWhileIdle` auch im Doze-Betrieb plus
      `ReminderWorker` als Sicherheitsnetz, beide auf dieselbe Uhrzeit
      verankert und zusammen höchstens eine Erinnerung pro Tag
      (`DailyReminder`/`ReminderPlan`), unabhängig vom Sync-Worker und
      ohne Netzpflicht; Einstellungen mit Status, nächster Erinnerung und
      Test-Benachrichtigung)
- [x] Suche in der Pflanzenliste (Name, Zimmer, Art; kombinierbar mit
      Zimmer-Filter, „Nur fällige Pflanzen" und Sortierung)
- [x] Minimalistische Listen-Kopfzeile: Lupe klappt das Suchfeld aus, nur der
      **aktuelle** Filter ist sichtbar (Tippen klappt die verfügbaren aus),
      die Sortierung ist ein reiner **Pfeil** mit aufklappbarer Optionsliste;
      zweites Antippen derselben Option kehrt die Reihenfolge um
- [x] Snooze/„Später gießen" für fällige Pflanzen: `Plant.snoozed_until`
      (1–10 Tage, `Store::snooze`), `due_at = max(Gießintervall, snooze)`,
      echtes Gießen löscht den Snooze (`Store::clear_snooze`), Button ⏰ nur
      bei Fälligkeit, Dialog mit Tages-Chips
- [x] Adaptives Intervall: `trend.rs` vergleicht die letzten drei echten
      Gießabstände mit dem Plan, `plant_trends` bietet die Anpassung per
      Pop-up an (kaufmännisch gerundet, proportional zur Basis), Ablehnen
      merkt den Wert (`trend_dismissed_days`), Übernehmen setzt
      `trend_baseline_at` gegen Ping-Pong und rechnet `interval_days` nach
- [x] Bestätigung beim Zurück/Abbrechen im Anlegen-Dialog, wenn bereits
      Eingaben vorhanden sind („Verwerfen" löscht auch das Foto)
- [x] Pflanzenfotos als Kartenhintergrund in der Liste (dunkler Scrim,
      überfällig rot getönt) und als Vorschau in den Dialogen
- [x] Export/Import des `BackupBundle`-JSON in den Einstellungen über den
      Android-Dateipicker (SAF); Import merged und dedupliziert Events
- [x] Toxizität für Haustiere/Kinder (#16) und Katalog auf 201 Arten: jedes
      Profil trägt `Toxicity` (`non_toxic` / `mildly_toxic` / `toxic`,
      ASPCA-Orientierung, Quellen in `docs/PLANT_CARE_RESEARCH.md`),
      `species_catalog`/`species_suggest`/`plant_list` liefern lokalisierte
      Labels/Hinweise, Anzeige/Warnung in Artenauswahl und Detailansicht;
      100 neue verbreitete Zimmer-/Kübel-/Gartenarten (37 mit eigenen
      DE/EN- und FR/ES/ZH/TL-Pflegehinweisen, 63 mit Wachstumsform-Profilen),
      EN/Namen/Formen/Hardiness vollständig ergänzt.
- [x] Lichtmessung über den Gerätesensor (#18, Android): `LightMeterDialog.kt`
      nutzt `TYPE_LIGHT` ohne neue Berechtigung, zeigt Lux/Mittelwert und die
      grobe Kategorie (schattig/indirekt hell/hell/direkte Sonne), vergleicht
      mit dem Lichtbedarf einer Pflanze bzw. aller Pflanzen in den
      Einstellungen und bietet „Lichtstufe übernehmen“ in Anlegen/Bearbeiten/
      Detail; Geräte ohne Sensor erhalten einen Hinweis. Keine Messwerte
      verlassen das Gerät, der Rust-Kern bleibt unverändert.
- [x] Topfgröße, Substrat, Drainage und Gießmengen-Empfehlung (#17):
      optionale Felder (`pot_size_cm`/Durchmesser, `pot_height_cm`,
      `pot_material`, `drainage`, `substrate`) in Anlegen/Bearbeiten und Sync;
      `watering.rs` liefert lokalisiert Menge (Art-Standardmenge ×
      Zylindervolumen/2-L-Referenz, geklemmt 0,4–2,5, auf 25 ml gerundet),
      Gießart, Staunässe-Risiko und Hinweise; Detailansicht zeigt Empfehlung,
      Altpflanzen ohne Topfdaten fallen auf die Art-Menge zurück (Schema v7).
- [x] Katalog auf 100 Arten erweitert (25 einzeln recherchiert, 75 über Wachstumsform-Profile); Umtopfen als Hinweis in den Pflegehinweisen; rc19 auf 101 Arten (Samt-Geldbaum *Crassula swaziensis* recherchiert, „Zebrakraut" als Alias für *Tradescantia zebrina*, „Zebrakraut Discolor" gleiche Pflege ohne eigenen Eintrag)
- [x] 4-Jahreszeiten-Profile pro Pflanze, stabiles Basisintervall,
      automatische Neuberechnung bei Monats-/Landeswechsel (Schema v2)
- [x] Mehrsprachigkeit: 6 volle Sprachen (inkl. artspezifischer Pflegetexte)
      + 16 UI-only-Sprachen, `configureLanguage`, reine Übersetzungsschichten
      ohne neue Pflegewerte
- [x] Standort pro Pflanze (drinnen / saisonal draußen / ganzjährig draußen)
      + Klimatisierung pro Pflanze statt global (`configure_plant_location`,
      `configure_plant_air_conditioning`, Schema v3 mit Einmal-Migration)
- [x] Pflanzenprofil um Licht- und Heizungsfaktor erweitert (`configure_plant_light`,
      `configure_plant_heating`, Schema v4); `species_catalog` und
      `plant_add`/`plant_update` kennen Standort, Licht und Heizung; die
      Frost-Warnung erscheint nach Landes-/Zonenwechsel erneut
- [x] Winterhärte für alle 201 Arten (`catalog/hardiness.rs`), Länderband +
      optionale USDA-Zone für US/CA/AU/CN/RU, Frost-/Jungpflanzen-/
      Zonen-Hinweise (`warnings.rs`, `plant_warnings`), nicht blockierend
- [x] Detailansicht beim Antippen (schmaler Fotoband, Art, Zimmer,
      Pflegehinweise, zuletzt gegossen/gedüngt, „Bearbeiten" öffnet den
      Bearbeiten-Dialog), Zimmer-Vorschläge aus bestehenden Pflanzen, Foto im
      Bearbeiten-Dialog änderbar (Kamera/Galerie/Entfernen), ziehbarer
      Fotoausschnitt mit `photo_focus_x/y` in Pflanze/FFI (kein Schema-Schritt)
- [x] Startbildschirm-Widget (`WaterMeWidget.kt`, klassisches `RemoteViews`):
      zeigt über `due()`/`plant_schedule()` die fälligen Pflanzen (max. 3 Namen
      + „+N weitere") oder die nächste fällige Pflanze samt Datum; Anheften
      aus den Einstellungen (`requestPinAppWidget`), Aktualisierung nach
      lokalen Änderungen, Sync, App-Start/Resume, Erinnerung und per Launcher
- [x] Urlaubsmodus/Pflegepause (`Settings.care_pause_until`, `configure_care_pause`):
      pausiert Fälligkeit/Erinnerungen bis zum Rückkehrdatum, bündelt
      Fälligkeiten am Rückkehrtag in `plant_schedule`, lässt Pflanzen-
      `updated_at` unangetastet; Pflanzensitter-Liste als lokalisiertes
      A4-PDF (`PdfDocument`/Canvas) über SAF-Picker (`PlantSitter.kt`).
- [x] Pflegekalender und Sammelaktionen: 📅-Umschaltung zwischen Liste und
      Agenda (7/30 Tage, Überfällig/Heute/Tage, Filter nach Zimmer und
      Aufgabe), Einzel-„✓“ und Mehrfachauswahl mit Sammel-Gießen/-Düngen
      (append-only pro Pflanze, danach `refreshSchedules`, Widget-Update und
      debounced Auto-Sync); `plant_schedule` liefert dafür zusätzlich
      `fertilizer_due_at`.
- [x] Benachrichtigungs-Schnellaktionen: je fälliger Pflanze eine
      gruppierte Notification mit „Gegossen“ und „Später gießen“ (3 Tage
      Snooze), `NotificationActionReceiver` (`exported=false`, `goAsync`),
      danach Notification-/Widget-Abgleich und einmaliger Sync bei
      verbundenem Ordner; in der App oder auf einem anderen Gerät versorgte
      Pflanzen verschwinden aus den Notifications (Sync alle 15 min, solange
      welche sichtbar sind); `POST_NOTIFICATIONS` bleibt direkt bei der
      Einrichtung (nach dem Onboarding) abgefragt.
- [x] Special Care: statt eines eigenen Düngen-Buttons bündelt ein
      Spezialpflege-Button Düngen, Blätter abwischen, Besprühen, Drehen,
      Rückschnitt, Schädlingskontrolle, Umtopfen und eigene Aufgaben mit Fälligkeit,
      Snooze, Erledigt-Historie, Aufgabenverwaltung pro Pflanze und
      Badge-Dialog; Schema v5 verteilt die Vorlagen an Bestandspflanzen.
      Einstellungen schalten zwischen „nur Gießen" und Zusatzaufgaben um.
      Kalender, Filter, Sammelaktion, Widget, Benachrichtigungen, Backup/Sync
      transportieren die Aufgaben und append-only Events.
- [x] Symptom-Ratgeber (#14): 16 häufige Probleme offline in
      `crates/water-me-core/src/symptom/` (Erkennungsmerkmale, Ursachen,
      Sofortmaßnahmen, Vorbeugung, Disclaimer; DE + EN/FR/ES/ZH/TL),
      FFI `symptom_guide`, `SymptomGuideDialog.kt` aus der Detailansicht.
- [x] Pflanzentagebuch (#15): `Settings.diary_enabled` (Default aus,
      Hinweis auf Speicher/Sync-Bandbreite), Tagebuch-Symbol pro Pflanze,
      lokalisierte Timeline aus allen Special-Care- und letzten 5
      Gießereignissen, Polaroid-Galerie mit max. 10 Fotos (Profilfoto zuerst),
      Löschen mit Bestätigung fürs Profilfoto, Profilfoto wählen, Schema v6,
      SAF-Sync der Tagebuchfotos, `PlantDiaryDialog.kt`.
- [x] Sammlung/Zusatzfelder, Statistik, CSV und Etiketten (#20):
      `Settings.extra_fields_enabled` (Default aus, geräte-lokal) schaltet
      genauen Standort (`location_detail`), Barcode (eingeben/generieren),
      Preis, Kaufdatum, Tags und Notizen pro Pflanze in Anlegen/Bearbeiten/
      Detail ein; Speicherung als `serde(default)`-JSON ohne Schema-Schritt,
      Backup/Sync nimmt sie mit. Bei aktivem Schalter erscheint in den
      Einstellungen „Statistik anzeigen“ (`collection_stats` aus
      `collection.rs`). Unabhängig davon lassen sich druckfertige
      A4-Pflanzenetiketten (Name + Pflegehinweise) oder QR-Etiketten
      (`PlantLabels.kt`, ZXing) als PDF exportieren; der QR-Code verweist auf
      `de.waterme://plant/<id>` und öffnet die Detailansicht direkt in der App
      (Manifest-Intent-Filter, Deep-Link-Handling). Zusätzlich CSV-Export über
      SAF (`export_plants_csv`, UTF-8-BOM, Semikolon, CRLF).
- [x] Tablet-/Landscape-Kachelansicht (#19, angepasst): ab 600 dp
      Inhaltsbreite `LazyVerticalGrid` mit adaptiven Kacheln (`PlantTile.kt`,
      Foto-Header, Auswahl, Tagebuch, Gießen/⏰/Spezialpflege) statt der
      Zeilenliste; Smartphones behalten das bisherige Layout, Detail bleibt
      Dialog (keine Side-Panel-Aufteilung). `configChanges` für Rotation/
      Größenänderung erhält Eingaben und Dialogzustände.
- [ ] Katalog-Übersetzungen für die 16 UI-only-Sprachen (derzeit EN-Fallback),
      Topfgröße/Substrat, weitere Arten (Philodendron, Alocasia …)
- [ ] Play-Store-Vorbereitung (Listing, Datenschutz, App-Bundle)
