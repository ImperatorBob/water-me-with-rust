# Water Me – Arbeitsanweisungen für Agenten

## Projekt

Rust-Rewrite der Flutter-App *Water Me* (Fork `abertschi/water-me`), als
plattform-unabhängiger Kern für eine spätere Android-App. Der
Flutter-Stand liegt auf dem Branch `legacy/flutter`; `master` enthält nur Rust.

## Layout

- `crates/water-me-core` — Bibliothek: `model`, `store` (SQLite), `backup`,
  `cloud`, `remote`, `sync`. **Kein UI, kein Async-Runtime, kein HTTP-Client,
  keine OS-spezifischen Crates.** Netzwerk-I/O läuft über den injizierbaren
  `HttpTransport`-Trait.
- `crates/water-me-http` — `UreqTransport`, die einzige HTTP/TLS-Abhängigkeit.
- `crates/water-me-oauth` — OAuth 2.0 PKCE (S256), Token-Exchange/Refresh.
- `crates/water-me-core/src/crypto.rs` — AES-256-GCM E2E-Backup-Verschlüsselung.
- `crates/water-me-core/src/catalog.rs` — 201 Pflegeprofile (75 mit eigenen
  artspezifischen DE/EN-Texten inkl. 37 neuer Arten aus #16, 126 `grow()` +
  `GrowthForm`-Defaults; die 37 neuen recherchierten Arten haben auch
  FR/ES/ZH/TL-Artspezifika), Vorschläge, Klima (Land/Monat/Hemisphäre),
  `Language`/`localized()` (6 volle Sprachen + `UiOnly` für 16 UI-only),
  Toxizitätsfeld `Toxicity` (`non_toxic` / `mildly_toxic` / `toxic`) pro Art
  plus lokalisierte `toxicity_label`/`toxicity_note`; `src/catalog/en.rs` =
  vollständige EN-Texte, `tier2.rs` = FR/ES/ZH/TL-Namen + Wachstumsform-Texte,
  `forms.rs` = Wachstumsform je Art, `species_{fr,es,zh,tl}.rs` =
  artspezifische Pflegetexte (**alle nur Texte**); Quellen in
  `docs/PLANT_CARE_RESEARCH.md`.
- Arten-/Klimadaten nie raten: Änderungen an Pflegewerten gehören in `catalog.rs`
  UND in die Recherche-Doku (mit Quelle). Alle Werte sind in der UI überschreibbar.
  Übersetzungen ändern **nie** Pflegewerte — sie gehören nur in `catalog/en.rs`,
  `tier2.rs` bzw. `species_*.rs`; wo kein Trivialname belegt ist, botanischen
  Namen verwenden statt zu erfinden.
- `WateringSchedule.base_interval_days` ist die stabile, nutzer-/artgewählte
  Basis; `interval_days` ist abgeleitet und wird von `Store::refresh_schedules`
  bei Monats-/Landeswechsel neu geschrieben. Neue Pflanzen IMMER beides setzen
  (4 `seasonal_factors` via `catalog::full_seasonal_factors`). Schema-Änderung
  = `SCHEMA_VERSION` erhöhen + Migration in `Store::migrate`.
  `refresh_schedules` darf `updated_at` nicht antasten (kein Sync-Churn).
- `crates/water-me-core/src/remote.rs` — 6 Provider (Drive, Dropbox, OneDrive,
  WebDAV, S3/SigV4), alle über `HttpTransport` offline testbar.
- `crates/water-me-ffi` — UniFFI-Fassade (`WaterMeApp` + OAuth-Funktionen), JSON-API für Kotlin.
- `crates/water-me-cli` — clap-CLI (`water-me`), Consument des Kerns.
- `bindings/` — generierte Kotlin-Bindings (eingecheckt, nicht editieren).
- `mobile/` — Android-App (Gradle-Projekt) + JVM-Demo; `docs/ARCHITECTURE.md` — Zielbild, Schema, Merge-Policy.
- `.android-tools/` — **gitignorierte** projektlokale Android-Toolchain (JDK 17, SDK/NDK r27,
  Gradle 8.11.1, cargo-ndk). Nie einchecken. `scripts/setup-android.ps1` richtet sie ein,
  `scripts/android-env.ps1` lädt die Umgebung, `scripts/build-android.ps1` baut die `.so`.
- `scripts/build-android-app.ps1` baut das Debug-APK; Sync-Tests: `gradle -p mobile/android :app:testDebugUnitTest`; `.github/workflows/android.yml` ist ein manueller APK-Workflow.

## Pflichtbefehle (vor Commit / nach Mehrfach-Änderungen)

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Gleiche Schritte: Skill `@rust-check` und `.github/workflows/ci.yml`.
`cargo fmt --all` behebt Formatierung; `-- --check` prüft nur.

## Konventionen

- Nach jeder Änderung an einer Pflanze `Plant::touch()` aufrufen, sonst greift
  Last-Write-Wins beim Sync nicht.
- Gieß-Events (`WateringEvent`) sind append-only; nie mutieren, neue ID
  verwenden.
- Schema-Änderungen: `store::SCHEMA_VERSION` erhöhen **und** geordneten
  Migrationsschritt in `Store::migrate` ergänzen.
- Backup-Änderungen: `backup::BACKUP_SCHEMA_VERSION` nur bei Breaking Changes
  erhöhen; `BackupBundle::validate` lehnt neuere Versionen ab.
- Neuer Cloud-Dienst = ein `impl CloudProvider` in `remote.rs` (nur über
  `HttpTransport::send`) + `ProviderKind`-Variant + Token-Feld in
  `CloudCredentials` + Registrierung in `create_provider`. Tests mit
  `remote::tests::FakeTransport` (offline). Keine Tokens/Credentials in Core,
  DB, Backups oder Repo; OAuth gehört in die Plattform-App.
- Credentials kommen zur Laufzeit aus `CloudCredentials::from_env()` (CLI) bzw.
  dem Plattform-OAuth/Keystore: `WATER_ME_*_TOKEN`, `WATER_ME_WEBDAV_URL` (+ `_USER`/`_PASSWORD`),
  `WATER_ME_S3_BUCKET`/`_ACCESS_KEY`/`_SECRET_KEY` (optional `_ENDPOINT`/`_REGION`),
  `WATER_ME_BACKUP_KEY` (64 Hex-Zeichen, E2E). Alle sechs Provider sind implementiert.
- Tests nutzen `Store::in_memory()` und temporäre Verzeichnisse, niemals die
  echte `water-me.db`.
- Nach Änderungen an `crates/water-me-ffi/src/lib.rs` (exportierte Methoden)
  **immer** `./scripts/generate-bindings.ps1` laufen lassen und die Dateien
  unter `bindings/` mitcommitten. Nur Primitive/Strings über die FFI-Grenze.
  `plant_add` nimmt `last_watered_at` und `last_fertilized_at`
  (`JJJJ-MM-TT`) und legt damit append-only `WateringEvent`s an. Fehlt ein
  Datum, startet der jeweilige Zyklus mit „jetzt" (nicht mehr sofort fällig);
  ohne Dünge-Intervall wird kein Dünge-Event angelegt. Android- und
  JVM-Wrapper sowie Bindings bei Signaturänderungen mitziehen.
- **FFI-Argumentlimit (AArch64/JNA):** jede `String`/`Option<…>`-Argument wird
  als 24-Byte-`RustBuffer` by value übergeben; AArch64 hat 8 Argumentregister
  (x0 Handle, x7 Status) → **höchstens 6 `RustBuffer`-Argumente pro exportierter
  Methode**. Das von JNA (< 3.7.1) gebündelte libffi hat einen Slab-Bug
  (libffi 3.7.1, Juli 2026: „aarch64: Fix argument slab under-budget for large
  by-value structs“): mehr als 6 Buffer → Stack-Spill → `RustBuffer length
  exceeds capacity`. Viele Felder deshalb in ein `#[derive(uniffi::Record)]`
  mit `Default` packen (`NewPlant`, `PlantChanges`); Records enthalten nur
  Primitive/Strings. Test `ffi_shims_stay_within_eight_arguments` prüft die
  generierten Bindings.
- Android: Foto beim Anlegen wahlweise Kamera (`TakePicture` + FileProvider,
  Datei VORHER anlegen, **absoluten Pfad** merken, nie `content://`-`uri.path`)
  oder Galerie (`GetContent`, in `filesDir` kopieren). Fotos laufen durch
  `PhotoStore` (max. **1600 px** lange Kante, JPEG-Qualität **82**,
  EXIF-Drehung) und landen dauerhaft unter `filesDir/photos/`; Kamera-Temp im
  `cacheDir` danach löschen. Beide Launcher mit
  try/catch absichern. Die App deklariert **keine** `CAMERA`-Permission
  (sonst `SecurityException` bei `ACTION_IMAGE_CAPTURE`). UI-Texte immer über
  `R.string.*`; neue Strings in **alle** `values-*/` legen (**347 Keys**).
  Beim ersten Start zeigt die App ein vierseitiges Onboarding
  (`OnboardingScreen.kt`, `KEY_ONBOARDING_DONE` in `SharedPreferences`) mit
  eigenen Vektor-Illustrationen (`res/drawable/onboarding_{1..4}.xml`); in
  den Einstellungen ist es über „Einführung erneut ansehen“ wieder
  aufrufbar. Die `POST_NOTIFICATIONS`-Abfrage kommt erst nach dem Onboarding
  (nicht davor).
  Home-Screen-Widget (`WaterMeWidget.kt`, klassisches `RemoteViews`, kein
  Compose): zeigt die aktuell fälligen Pflanzen (max. 3 Namen + „+N weitere")
  oder wenn keine fällig ist die nächste fällige Pflanze samt Datum; Daten
  ausschließlich aus Rust (`due()`/`plant_schedule()`), kein Nachbau der
  Klimaformel in Kotlin. Anheften über „Widget hinzufügen" in den
  Einstellungen (`requestPinAppWidget`, mit Fallback-Hinweis). Aktualisierung
  nach `reload()`/lokalen Aktionen, nach Sync (`SyncWorker`/Auto-Sync), bei
  App-Start/Resume, durch `ReminderWorker` und per Launcher
  (`updatePeriodMillis` 30 min). Texte in allen 23 Sprachen, Farben über
  `values/` + `values-night/` (`wm_widget_*`).
- Urlaubsmodus/Pflegepause: `Settings.care_pause_until` (Datum, geräte-lokal,
  nicht im Backup; `#[serde(default)]`), gesetzt über
  `configure_care_pause(until)` (`JJJJ-MM-TT` in der Zukunft oder `None`).
  Aktiv solange `today < until`: `Store::due`/`fertilizer_due`/`special_care_due`
  liefern nichts,
  `plant_schedule` klemmt `due_at` auf den Rückkehrtag und setzt
  `days_overdue`/`fertilizer_due_soon` auf 0/false; am Rückkehrtag erscheinen
  alle fälligen Pflanzen gebündelt. Pflanzen werden dabei nicht verändert
  (kein `updated_at`-Churn). `stats` liefert `care_pause_until` (aktiv oder
  null); Liste zeigt ein Banner mit „Pflegepause beenden“. Die
  Pflanzensitter-Liste (`PlantSitter.kt`, `buildPlantSitterPdf`) wird in
  Kotlin aus `plants()`/`plant_schedule()`/`stats()` als gestaltetes A4-PDF
  gerendert (`android.graphics.pdf.PdfDocument`, Canvas, Pflanzenkarten,
  Pagination, Kopf-/Fußzeile; alle Labels über `R.string.*`, Datum über
  `formatDateValue`) und per SAF `CreateDocument("application/pdf")`
  exportiert (keine zusätzliche Bibliothek nötig).
- Pflegekalender + Sammelaktionen (`PlantListScreen.kt`): Kopfzeile schaltet
  per 📅 zwischen Liste und Kalender (7/30 Tage), Einträge kommen aus
  `plant_schedule()` (`due_at` + `fertilizer_due_at` sowie die Special-Care-
  Aufgaben in `special_care_tasks`, lokal gruppiert in Überfällig/Heute/Tage),
  Filter nach Zimmer (Filter-Chip) und Aufgabe (Alle/Gießen/Spezialpflege),
  „✓“ markiert einzeln. ☐/☑ startet die Mehrfachauswahl (Liste + Kalender);
  Sammel-Gießen legt pro Pflanze ein append-only Event an (`water`),
  Sammel-Spezialpflege erledigt je Pflanze die fälligen Aufgaben
  (`special_care_complete`, nacheinander je Aufgabe), danach
  `refreshSchedules()`, `reload()` (inkl. Widget-Update) und gebündelter
  `scheduleAutoSync()`. Datumsgrenzen über lokale Zeitzone, keine
  Klimaformel in Kotlin.
- Benachrichtigungen mit Schnellaktionen (`DueNotifications.kt`,
  `NotificationActionReceiver.kt`): je fälliger Pflanze eine Notification
  (Titel = Pflanzenname, Text = Zimmer · „fällig am …“ plus ggf. fällige
  Spezialpflege-Aufgaben, Small-Icon `ic_launcher_monochrome`) plus Summary;
  Pflanzen mit ausschließlich fälliger Spezialpflege erhalten eine Erinnerung
  ohne Gieß-Aktion; Aktionen „Gegossen“ (`water`) und
  „Später gießen“ (`snooze` 3 Tage, kein Gieß-Event). Der Receiver ist
  `exported="false"`, läuft mit `goAsync()` auf `Dispatchers.IO`, ruft
  danach `refreshSchedules()`, gleicht die Notifications ab (`DueNotifications.update`),
  aktualisiert das Widget und enqueued bei verbundenem SAF-Ordner einen
  einmaligen `SyncWorker` (Netz-Constraint). Gepostete Notification-IDs
  werden in `SharedPreferences` (`active_notification_ids`) gemerkt und vor
  jeder neuen Erinnerung bzw. bei Pflegepause (`cancelAll`) entfernt.
  **Erinnern und Abgleichen strikt trennen:** `DueNotifications.post` legt neue
  Notifications an und wird **nur** von `DailyReminder.run` aufgerufen;
  überall sonst (`reload()`, `SyncWorker`, Receiver, Einstellungen)
  `DueNotifications.update`, das nur Erledigtes entfernt, nichts Neues anlegt,
  nichts Weggewischtes zurückholt und nie klingelt. Der Receiver führt eine
  Aktion nur aus, wenn die Pflanze laut `due()` noch fällig ist (kein doppeltes
  Gießen). Solange Erinnerungen sichtbar sind und ein Sync-Ordner verbunden
  ist, läuft `SyncWorker` alle 15 min (`watchWhileRemindersVisible`), damit auf
  einem anderen Gerät gegossene Pflanzen verschwinden; beim Verlassen der App
  mit offenem Auto-Sync übernimmt `SyncWorker.enqueueNow`.
  `POST_NOTIFICATIONS` wird weiterhin **direkt bei der Einrichtung** (nach
  dem Onboarding) abgefragt, nicht erst beim Aktivieren in den Einstellungen.
  `AlertDialog`-Textbereich mit `heightIn(max = 0.58 * screenHeightDp)`
  begrenzen, sonst rutschen Speichern/Abbrechen aus dem Bildschirm.
  Zurück/Abbrechen im Anlegen-Dialog fragt bei bereits eingegebenen Daten
  (Name, Zimmer, Art, Intervalle, Pflegehinweise, Foto, Datum) über
  `confirm_discard_*` nach; „Verwerfen" löscht auch das komprimierte Foto.
- Fotos erscheinen in der Pflanzenliste als Kartenhintergrund (`PlantPhoto.kt`,
  dunkler Scrim, überfällig rot getönt) und als Vorschau in den Dialogen; für
  Listen wird auf max. 480 px herunterskaliert dekodiert. Im Backup steckt nur
  der Pfad, nicht die Bilddatei.
- Export/Import in den Einstellungen nutzen `backup_export`/`backup_import`
  über den SAF-Picker (`CreateDocument`/`OpenDocument`, keine
  Speicher-Permission). Import **merged** und dedupliziert Events, löscht
  nichts; danach `onLocalDataChanged` → `settingsEpoch` neu laden und
  `autoSyncEpoch` für den Cloud-Push erhöhen.
- Cloud-Sync auf Android läuft ohne OAuth-Client-ID über einen per
  `OpenDocumentTree` gewählten SAF-Ordner (`FolderSync.kt`,
  `KEY_SYNC_FOLDER_URI`, persistierbarer Read/Write-Grant). Welche Dateien
  gelesen/geschrieben werden, entscheidet `SnapshotExchange.kt` (ohne
  Android-Abhängigkeit, JVM-Tests in `app/src/test`,
  `gradle :app:testDebugUnitTest`). **Zwei Wege gleichzeitig, beide nötig:**
  eigene Datei `water-me-sync-<id>.json` (stabile ID in
  `noBackupFilesDir/sync-device-id`, nicht im Android-Backup) **und**
  gemeinsame Datei `water-me-sync.json`. Grund: Drives DocumentsProvider kann
  Dateien ausblenden, die ein anderes Gerät angelegt hat (Issue #24); nur die
  eigene Datei reicht deshalb nicht. Die gemeinsame Datei wird angelegt, wenn
  sie fehlt, vor dem Schreiben erneut gelesen/gemergt und **nur geschrieben,
  wenn das Gerät etwas beiträgt** (`SnapshotContent.addsTo`), damit ein
  veralteter Stand nichts zurückdreht. Dateinamen sind auf Drive **nicht
  eindeutig**: gleichnamige Dateien immer alle mergen, nie über
  `Map<Name, Uri>` auf eine reduzieren. Einmal gesehene Dokument-IDs stehen in
  `sync_known_docs` und bleiben erreichbar, wenn die Listung sie auslässt.
  `listDocuments` wartet bei `EXTRA_LOADING` bis zu 10 s auf die frische
  Listung. Nicht importierbare Snapshots werden nie überschrieben.
  Top-Bar-„Verbinden" öffnet den Picker,
  „Sync" gleicht sofort ab (Spinner + Snackbar); Auto-Sync läuft beim
  App-Start/Resume, nach lokalen Änderungen (Gießen, Spezialpflege, Anlegen,
  Bearbeiten, Snooze, Trend, Einstellungen) gebündelt ~2 s später und still
  bei 0 Änderungen, plus `SyncWorker` alle 6 h. In den Einstellungen Ordner
  wählen/wechseln/trennen. Funktioniert mit jedem DocumentsProvider (Drive,
  OneDrive, Nextcloud, lokal). OAuth bleibt optional in Core/FFI für
  CLI/Desktop. **Fotos** werden optional (Schalter „Fotos mitsynchronisieren“
  in den Einstellungen, `KEY_SYNC_PHOTOS`, Default an) mitgespiegelt: Im
  Export-JSON steht `photo_path` als relativer, inhaltsadressierter Name
  `water-me-photo-<sha256-16>.jpg`, die Datei liegt daneben im Sync-Ordner
  (bereits vorhandene Hashes werden nicht erneut hochgeladen); beim Import
  werden relative Namen unter `filesDir/photos/` aufgelöst (fehlende Fotos
  herunterladen), nicht existierende geräte-lokale Pfade geleert; ein
  existierender lokaler Pfad mit gleichem Inhalt bleibt erhalten (sonst
  Scheinkonflikt bei jedem Sync). `backup::import_bundle` meldet keinen
  Konflikt für reine Ableitungen/geräte-lokale Felder (`schedule.interval_days`,
  `photo_path`, `diary_photos[].path`) oder v5-geseedete Standardaufgaben bei
  fehlenden Tasks im Alt-Bundle. Das manuelle Backup-JSON enthält weiterhin
  nur Pfade.
- Benachrichtigungen: `SyncWorker` macht nur noch Sync (alle 6 h, Netz nötig,
  SAF-Ordner falls verbunden, sonst No-op);
  `ReminderWorker` erinnert täglich zur in `SharedPreferences`
  (`notify_hour`/`notify_minute`, Default `09:00`) gewählten Zeit unabhängig
  vom Netz. `WaterMeApplication.ensureReminderScheduled` plant Alarm und Worker
  bei App-Start, nach jeder Erinnerung und beim Ändern der Uhrzeit
  (`timeChanged = true`) auf dieselbe Uhrzeit (`UPDATE` +
  `setNextScheduleTimeOverride`; ein periodischer Worker zählt sonst 24 h ab dem
  letzten Lauf und bleibt nach einer Verspätung dauerhaft verschoben). Beide
  laufen über `DailyReminder.run`; `reminder_next_at` ist die gemeinsame Sperre
  (einmal pro Tag, `ReminderPlan.kt`, JVM-Tests). Eine überfällige, noch nicht
  ausgelöste Erinnerung wird nachgeholt statt auf morgen verschoben. Zusätzlich plant `ReminderAlarm` einen
  `AlarmManager.setAndAllowWhileIdle`-Alarm (feuert auch im Doze-Betrieb,
  `ReminderAlarmReceiver` trägt sich selbst für den Folgetag neu ein und
  stellt ihn nach Reboot/App-Update/Zeitänderung wieder her); WorkManager
  bleibt als Sicherheitsnetz. Einstellungen zeigen Status
  (`DueNotifications.isBlocked`: Permission/Kanal blockiert?) und
  „Nächste Erinnerung“ plus „Test-Benachrichtigung senden“.
- In-App-Ereignislog (`EventLog.kt`): Sync-/Foto-Fehler, Sync-Ergebnisse,
  Backup-Importfehler, Abstürze und Erinnerungs-Alarme landen begrenzt
  (max. 64 KB, danach letzte 32 KB) in `filesDir/waterme-log.txt`
  (`adb shell run-as de.waterme cat files/waterme-log.txt`).
  In den Einstellungen unter „Fehlende Pflanzen oder Bugs melden“:
  „Bug mit Log melden“ öffnet ein neues GitHub-Issue mit vorbefülltem
  Diagnose-Block (Version, Android/Gerät, Locale, Log, letzter Crash; auf
  4000 Zeichen gekürzt, dabei bleiben die **neuesten** Einträge erhalten) und
  kopiert den vollständigen Log in die Zwischenablage; „Log kopieren“ kopiert
  ihn ohne Browser. Jeder Sync loggt zusätzlich
  `start files=… read=… jsonBytes=… folderFiles=… folderPhotos=… localPhotos=… localEvents=… localPlants=… inlinePhotos=… wantedPhotos=… incomingEvents=… newestIncomingEvent=… own=… authority=… names=[…]`,
  `import file=… added=… updated=… events=… conflicts=…`,
  `shared file written|up to date|not written …`, `export file=… bytes=…`,
  ggf. `duplicate files name=… count=…` und
  `done added=… updated=… events=… incomingFiles=… incomingEvents=… exportEvents=… newestIncoming=… newestExport=… photosUp=… photosDown=… conflicts=… photoErrors=…`
  (Diagnose für Gieß-Status-Sync). `FolderSync.sync` serialisiert alle Syncs
  prozessweit (UI, SyncWorker) und ruft nach dem Import `refreshSchedules`.
  Jede Datei ist ein vollständiger Snapshot; Events werden über die
  Event-IDs dedupliziert, Pflanzen LWW gemergt. Ein unlesbarer Snapshot wird
  geloggt und übersprungen, statt den ganzen Sync abzubrechen.
  Gecachte Fotos mit relativer Referenz (`files/photos/water-me-photo-*.jpg`),
  die im Sync-Ordner fehlen, werden beim Export erneut hochgeladen.
  Fehlt ein referenziertes Foto in der Provider-Listung, sucht
  `searchDocument` es per `DocumentsContract.buildSearchDocumentsUri`
  direkt beim Provider (Hash-Prüfung beim Download); die Provider-Authority
  steht im Sync-Log. Grund: Samsungs Drive-Integration liefert eine veraltete/
  gefilterte Ordnerliste, während die Drive-App die Dateien zeigt.
  Findet auch die Provider-Suche die Datei nicht, greift der Inline-Transport:
  Gerät A schreibt die fehlenden Fotonamen als `photo_inline_wanted` in seinen
  Snapshot, Gerät B bettet genau diese Fotos als Base64 in `inline_photos`
  ein (Hash-geprüft) und gibt unbeantwortete Wünsche weiter; das anfragende
  Gerät legt die Fotos in
  `files/photos/` ab und liest sie danach lokal. Kein Upload, wenn der
  Content-Hash schon als Referenz in der JSON steht (verhindert Duplikate bei
  unvollständiger Ordnerliste).
- Symptom-Ratgeber (#14): `crates/water-me-core/src/symptom/` liefert 16
  häufige Hauspflanzen-Probleme (Gelbe Blätter, braune Spitzen, Welke,
  Wurzelfäule/Staunässe, Spinnmilben, Trauermücken, Wollläuse, Schildläuse,
  Thripse, Blattläuse, Sonnenbrand, Überdüngung, Nährstoffmangel, lange
  Triebe, Blattabfall, Knospenabfall) mit Erkennungsmerkmalen, Ursachen,
  Sofortmaßnahmen und Vorbeugung plus Disclaimer („keine Ferndiagnose“).
  Inhalte sind rein qualitativ, auf Deutsch kanonisch und in EN/FR/ES/ZH/TL
  übersetzt; UI-only-Sprachen fallen auf Englisch zurück (Quellen in
  `docs/PLANT_CARE_RESEARCH.md`). FFI: `symptom_guide` (folgt
  `configure_language`). Android: `SymptomGuideDialog.kt`, erreichbar über
  „Symptom-Ratgeber“ in `PlantDetailDialog.kt`, komplett offline; neue
  Labels in allen 23 `values-*/strings.xml`.
- Pflanzentagebuch (#15): `Settings.diary_enabled` (geräte-lokal,
  `serde(default)` = **aus**, nicht im Backup) schaltet das Tagebuch-Symbol
  📔 pro Pflanze in Liste und Detailansicht frei; die Option steht mit
  Speicher-/Bandbreiten-Hinweis in den Einstellungen. `crates/water-me-core/
  src/diary.rs` baut `plant_diary(needle)` aus **allen** Special-Care-
  Ereignissen (inkl. Dünger) und den **letzten 5** echten Gießereignissen,
  dazu Foto-Einträge; die Sätze sind aus Sicht der Pflanze in DE/EN/FR/ES/
  ZH/TL lokalisiert (UI-only → EN). Synthetische Basis-Ereignisse
  (`WateringEvent.seeded`), die beim Anlegen/Migrieren nur den Zyklusstart
  markieren, erscheinen **nicht** im Tagebuch; alte Seeds ohne Flag werden
  über deterministische v5-IDs bzw. den Anlegezeitpunkt erkannt, explizit
  eingegebene „Zuletzt gegossen/gedüngt“-Daten bleiben sichtbar. Fotos liegen
  in `Plant.diary_photos`
  (`id`, optionaler geräte-lokaler `path`, `added_at`) zusätzlich zum
  Profilfoto `Plant.photo_path`; das Profilfoto erscheint immer zuerst,
  maximal **10** sichtbare Fotos pro Pflanze. FFI: `configure_diary`,
  `plant_diary`, `plant_diary_add_photo`, `plant_diary_remove_photo`
  (`"profile"` löscht das Profilfoto), `plant_diary_set_profile_photo`
  (altes Profilfoto bleibt als Tagebuchfoto erhalten). `PlantDiaryDialog.kt`
  zeigt Polaroid „Meine Fotos“, Galerie/Kamera über `PhotoStore`, Löschen
  (Profilfoto nur nach Bestätigung), Profilfoto wählen und die Timeline.
  SAF-Sync spiegelt `diary_photos[].path` genauso inhaltsadressiert wie
  `photo_path`; `backup_import` behandelt abweichende lokale Fotopfade bei
  gleichem `updated_at` als äquivalent (kein Scheinkonflikt), und Schema v6
  bereinigt doppelte/leere Tagebuch-Foto-IDs ohne `updated_at`-Churn.
- Lichtmessung (#18, nur Android): `LightMeterDialog.kt` liest
  `SensorManager`/`Sensor.TYPE_LIGHT` ohne neue Manifest-Berechtigung
  (insbesondere kein `CAMERA`), mittelt rollierend über 3 s und zeigt
  aktuellen Lux-Wert, Mittelwert und grobe Kategorie (`low` < 250 lx,
  `indirect` < 1.500 lx, `bright` < 10.000 lx, sonst `direct`; Kalibrierung
  nur Orientierung, keine Datenübertragung). Vergleich mit dem Lichtbedarf
  (`matchLight`: niedrige Pflanzen tolerieren indirekt, indirekte tolerieren
  hell; sonst zu dunkel/zu hell) in Anlegen/Bearbeiten/Detailansicht
  („Lichtstufe übernehmen“) und in den Einstellungen gegen alle Pflanzen;
  Geräte ohne Sensor erhalten einen klaren Hinweis statt Absturz. Kern bleibt
  plattformunabhängig; neue Labels in allen 23 `values-*/strings.xml`.
- Topf, Substrat, Drainage & Gießmengen-Empfehlung (#17):
  `Plant.pot_size_cm` (Durchmesser), `pot_height_cm`, `pot_material`
  (`terracotta`/`plastic`), `drainage` (`Option<bool>`) und `substrate`
  (`peat_based`/`mineral`/`cactus`/`orchid_bark`) sind optional
  (`serde(default)`, Schema v7; Altbestand bleibt `None` und funktioniert).
  `watering.rs` berechnet eine transparente Orientierung: Art-Standardmenge
  für ~2-L-Referenztopf, linear mit dem Zylindervolumen aus Durchmesser/Höhe
  skaliert (Faktor 0,4–2,5, Rundung auf 25 ml); ohne Topfdaten bleibt die
  Art-Menge. Substrat/Topfmaterial/Drainage steuern Gießart (durchdringend,
  von unten, durchspülen, durchtränken+durchtrocknen, vorsichtig ohne
  Drainage), Staunässe-Risiko und Hinweise. FFI: `watering_advice(draft)` für
  Live-Vorschau, `plant_list`/`plant_add` liefern `watering_advice` mit;
  `NewPlant`/`PlantChanges` tragen die neuen Felder (Bindings regeneriert).
  Android: `PotAndSubstrateFields`/`WateringAdvicePreview` in Anlegen/
  Bearbeiten („Gießmenge übernehmen“ überschreibt `amount_ml`),
  `WateringAdviceDetails` in der Detailansicht; alte Pflanzen ohne Daten
  zeigen die Art-Standardmenge mit Hinweis.
- SAF-Sync (`FolderSync.kt`): `isConfigured()` prüft die persistierte
  Leseberechtigung (Android-Backup stellt SharedPreferences nach einer
  Neuinstallation ohne SAF-Grant wieder her → Ordner muss neu gewählt werden);
  Foto-Fehler beim Upload/Download werden gesammelt, geloggt und in der
  Sync-Meldung (`sync_folder_photo_errors`) angezeigt; Upload versucht
  `image/jpeg` mit Fallback `application/octet-stream`, Downloads werden per
  Hash geprüft. `TokenStore` ist lazy/selbstheilend und von Backup/
  Geräteübertragung ausgeschlossen; `CrashLog` schreibt unbehandelte
  Ausnahmen nach `filesDir/last-crash.txt`.
- Sammlung/Zusatzfelder, Statistik, CSV, Etiketten & QR (#20):
  `Settings.extra_fields_enabled` (geräte-lokal, `serde(default)` = **aus**,
  FFI `configure_extra_fields`, sichtbar in `stats`) blendet pro Pflanze
  `location_detail` (genauer Standort), `barcode` (frei eingebbar oder in der
  App per „Generieren“ erzeugt), `price`, `acquired_on` (Kaufdatum), `tags`
  (kommagetrennt) und `notes` in Anlegen/Bearbeiten/Detailansicht ein; die
  Felder liegen als `serde(default)`-JSON am `Plant` (kein Schema-Schritt,
  Backup/Sync transportiert sie, `Plant::touch()` beim Update). Bei aktivem
  Schalter erscheint in den Einstellungen „Statistik anzeigen“
  (`CollectionStatsDialog.kt`); die Zahlen kommen aus
  `crates/water-me-core/src/collection.rs` über FFI `collection_stats`
  (Pflanzen, Zimmer, Standorte, fällig/überfällig, Spezialpflege/Düngen,
  nächste Gießtermine, Preise, Barcodes, Tags, Arten, Kaufdaten). Unabhängig
  vom Schalter: (a) `export_plants_csv` erzeugt die Pflanzenliste als CSV
  (UTF-8-BOM, Semikolon, CRLF, Dezimalkomma, Quoting) über den SAF-Picker,
  (b) `PlantLabels.kt` druckt A4-Etiketten (2×4 pro Seite) mit Name und
  Pflegehinweisen oder als QR-Code (`com.google.zxing:core`), dessen
  `de.waterme://plant/<id>`-Link die Detailansicht direkt in der App öffnet
  (Manifest-Intent-Filter + `MainActivity`/`PlantListScreen`).
  Android: `PlantExtraFields.kt`, `CollectionStatsDialog.kt`,
  `PlantLabels.kt`; neue Texte in allen 23 `values-*/strings.xml` (347 Keys).
- Tablet-/Landscape-Layout (#19, vom Nutzer als Kachelansicht präzisiert):
  `PlantListScreen` misst die Inhaltsbreite mit `BoxWithConstraints`; ab
  **600 dp** erscheint statt der Zeilenliste ein `LazyVerticalGrid` mit
  `GridCells.Adaptive(260.dp)` (2 Spalten auf Tablet/breitem Landscape, mehr
  auf sehr breiten Fenstern) und `PlantTile.kt` (Foto-Header, Auswahlmodus,
  Tagebuch-Symbol, Gießen/⏰/Spezialpflege kompakt). Unter 600 dp bleibt die
  bisherige `LazyColumn` unverändert; die Detailansicht bleibt ein Dialog
  (keine Side-Panel-Aufteilung). `MainActivity` deklariert
  `configChanges` für Orientierung/Größenänderung, damit laufende Eingaben
  und Dialogzustände beim Drehen/Resize erhalten bleiben. Keine neuen
  Abhängigkeiten oder Strings.
- Deutsche **Anzeigetexte** (Katalog + `values/strings.xml`) immer mit
  ä/ö/ü/ß — nie `giessen`/`Staunaesse`/`Fruehjahr`/`ae`. Keys/Identifier
  bleiben ASCII. `tests/display_text.rs` + `fixtures/german-transliterations.txt`
  prüfen das; bei neuen Umschreibungen Fixture ergänzen.
- `plant_update` / `plant_remove` (Soft-Delete, `archived = true` + `touch()`)
  für Bearbeiten/Entfernen. **Standort, Licht, Heizung + Klimatisierung sind
  pro Pflanze** (`catalog::PlantClimate`): `Plant.location` (`indoor` /
  `outdoor_seasonal` / `outdoor_year_round`), `Plant.light` (`LightLevel`,
  wiederverwendet statt neuem Außenlicht-Feld), `Plant.heated_in_winter`
  (gilt für `Indoor` und `OutdoorSeasonal`, nie `OutdoorYearRound`) und
  `Plant.air_conditioned`; `Store::set_plant_profile` schreibt Profil,
  Saisonfaktoren (`catalog::seasonal_factors_for(care, profile)`) und
  `interval_days` in einem Schritt und ruft `Plant::touch()`.
  FFI: `configure_plant_location(needle, location, ac)`,
  `configure_plant_air_conditioning`, `configure_plant_heating`,
  `configure_plant_light`, plus `light`/`heated_in_winter` an
  `plant_add`/`plant_update`/`species_catalog`. Drinnen gilt 19–26 °C
  (`heat_amplitude` 0,15, mit A/C 0,0); draußen Sommer ×0,85,
  Frühjahr/Herbst ×0,95, ganzjährig Winter ×2,20, Hitze-Amplitude 0,30/0,35;
  draußen Lichtfaktor ×0,90 (Sonne) … ×1,20 (Schatten), drinnen nur Info;
  im Winter geheizt ×0,85. `seasonal_factors_for` klemmt auf 0,2–6,0.
  `Climate::heat_amplitude_at(month)` gibt `OutdoorSeasonal` in der kalten
  Jahreszeit das Indoor-Profil. Klima **immer** über
  `Store::climate_for(&plant, now)` (nicht `climate_at`) lesen — `climate_at`
  ist nur noch der Indoor-ohne-A/C-Fall. Das alte globale
  `Settings.air_conditioned` ist totes Legacy (Schema v3 kopiert es einmal).
  Schema v4 füllt `light` aus der Art und berechnet Saisonfaktoren neu.
  Schema v5 legt Bestandspflanzen mit bekannter Art die recherchierten
  Special-Care-Aufgaben an und startet deren Zyklus (deterministische
  ID-Formen, `updated_at` bleibt unangetastet). Schema v6 ergänzt
  `Plant.diary_photos` (bestehendes Einzelfoto bleibt Profilfoto) und
  bereinigt nur ungültige/doppelte Tagebuch-Foto-IDs. Schema v7 ergänzt
  optionale Topfdaten (`pot_height_cm`, `pot_material`, `drainage`,
  `substrate`), normalisiert Legacy-`pot_size_cm` auf 3-100 cm und lässt
  `updated_at` unangetastet. Schema v8 repariert fehlende Seed-Baseline-Events
  für Katalog-Special-Care-Aufgaben (`default:*`) und konfigurierte
  Düngezyklen (`repair_missing_care_baselines`, deterministische IDs,
  `seeded = true`, `updated_at` unangetastet), damit ein Sync/Import ohne
  Events nicht bei jeder Pflanze sofort alle Aufgaben fällig zeigt; derselbe
  Repair läuft nach jedem `import_bundle`. Beim Merge mit gleichem
  `updated_at` übernimmt `backup::import_bundle` zusätzlich einen nutzbaren
  gerätelokalen Fotopfad aus dem bereits übersetzten eingehenden Bundle, wenn
  der lokale Pfad fehlt/ tot ist (heruntergeladene Fotos werden sichtbar,
  ohne Sync-Churn oder Konflikte). `FolderSync` erhält relative
  Foto-Referenzen auch bei deaktiviertem Foto-Sync oder fehlender Datei und
  löscht sie nicht aus der geteilten JSON.
  Land in der App als **Auswahlliste**, kein Freitext. Nach Änderungen
  `settingsEpoch` erhöhen, damit `PlantListScreen` die neu berechneten
  Intervalle neu lädt; Land-/USDA-Zonenwechsel erhöht zusätzlich
  `climateEpoch`, damit die Frost-Warnung erneut erscheint.
- Winterhärte (`crates/water-me-core/src/catalog/hardiness.rs`): jedes der 100
  Profile hat ein Band (`Tender` +2 °C, `HalfHardy` −5, `FrostHardy` −10,
  `Hardy` −15, `VeryHardy` −30). **Neue Art ⇒ Pflichtzeile in `HARDINESS`.**
  `COUNTRY_ZONES` liefert das Länderband (42 Länder); für **US, CA, AU, CN, RU**
  ist ein einzelner Wert sinnlos → `Settings.usda_zone` (3–12,
  `configure_usda_zone`), sonst `ZoneMissing`. `warnings::outdoor_warning`
  liefert für ganzjährig draußen stehende Pflanzen `FrostRisk` /
  `JuvenileRisk` (`JUVENILE_SENSITIVE`, +4 °C, < 2 Jahre aus
  `Plant.acquired_on`) / `ZoneMissing`; `plant_warnings` gibt sie als JSON mit
  `name` zurück. Warnungen sind **Hinweise, keine Sperren** — nie eine
  Pflegezahl ohne Quelle in `docs/PLANT_CARE_RESEARCH.md` erfinden, und ohne
  Zone lieber gar nicht warnen als raten.
- `plant_seed_fertilization(needle, JJJJ-MM-TT)` legt ein append-only
  Dünge-Event an; `Store::last_watered` schließt `fertilized = true` aus
  (Düngen ist kein Gießen). `plant_schedule()` liefert `due_at`,
  `days_overdue`, `last_watered_at`, `last_fertilized_at`,
  `fertilizer_due_soon` pro Pflanze für rote Markierung/Sortierung/
  Vorbefüllung — Klimaformel **nicht** in Kotlin nachbauen.
  `plant_record_watering_at` korrigiert das letzte Gießdatum (append-only,
  `refresh_schedules` danach). `Store::last_watered`/`last_fertilized` ordnen
  nach Einfügezeit (`created_at`, `rowid`), damit eine rückdatierte Korrektur
  auch gegen das beim Anlegen gesetzte „heute“-Event gewinnt.
- **Special Care** (`crates/water-me-core/src/catalog/special.rs`,
  `SpecialCareKind`/`SpecialCareTask` in `model.rs`): bündelt das Düngen mit
  Blätter abwischen, Besprühen, Drehen, Rückschnitt, Schädlingskontrolle,
  Umtopfen (manuell zuzufügen, Default 730 Tage) und frei definierbaren
  `Custom`-Aufgaben. Die Default-Aufgaben je Art/
  Wachstumsform (inkl. artspezifischer Abweichungen) kommen aus
  `default_special_care_tasks`, sind deterministisch (`default:<kind>`) und
  werden beim Anlegen sowie per Schema-v5-Migration für Bestandspflanzen
  angelegt. Jede Aufgabe hat `id`, `kind`, `name`, `instructions`,
  `interval_days`, `seasonal_factors`, `enabled`, `snoozed_until` — die
  komplette Historie liegt append-only als `WateringEvent` mit
  `special_care_task_id`/`special_care_kind`
  (`WateringEvent::is_watering()` schließt Düngen und Special Care aus, der
  Gieß-/Dünge-Zyklus bleibt unverändert). Düngen bleibt als stabile virtuelle
  Aufgabe `FERTILIZE_TASK_ID = "fertilize"` aus `fertilizer_interval_days` +
  `last_fertilized` erhalten; `Plant.fertilizer_snoozed_until` gehört dazu.
  `Store::special_care_due(now)` liefert fällige Aufgaben (Fenster für
  Düngen `FERTILIZER_LEAD_DAYS` = 3 Tage, eigene Snoozes verschieben die
  Fälligkeit), `complete_special_care` legt das Event an und löscht den
  Snooze, `snooze_special_care` verschiebt 1–10 Tage,
  `add/update/remove_special_care_task` verwalten die Definitionen,
  `set_special_care_enabled` schaltet den reinen Gießmodus um
  (`Settings.special_care_enabled`, Default `true`, geräte-lokal, nicht im
  Backup). FFI: `configure_special_care`, `special_care_due`,
  `special_care_complete`, `special_care_snooze`, `special_care_tasks`,
  `special_care_kinds`, `special_care_add_task`, `special_care_update_task`,
  `special_care_remove_task` (`special_care_kinds` liefert zusätzlich
  `default_interval_days`); `plant_schedule`/`stats` liefern
  `special_care_enabled`/`special_care_due_count` bzw. `special_care_due`
  und pro Pflanze `special_care_tasks`; `fertilize` läuft über
  `complete_special_care`. Die UI zeigt statt eines eigenen Düngen-Buttons
  einen **Spezialpflege**-Button (braun, `FertilizeBrown`) mit Badge der
  fälligen Aufgaben; `SpecialCareDialog.kt` führt nacheinander durch die
  Aufgaben (Erledigt/Snooze), `SpecialCareTasksDialog.kt` (aus dem
  Bearbeiten-Dialog) verwaltet Aufgaben; Kalender, Filter, Sammelaktion,
  Widget, Benachrichtigungen und Detailansicht zeigen Special Care mit. Bei
  ausgeschalteter Spezialpflege ist der Zähler 0, `fertilizer_due_soon` false
  und die Aufgaben bleiben gespeichert. `title_due` ist
  `<action_water>: %1$d\n<action_special_care>: %2$d` (zwei Zeilen, Label
  zuerst, kein „Water Me"); die Texte dafür in allen 23 Sprachen aus
  `action_water`/`action_special_care` bilden. Gieß-Button blau
  (`WaterBlue`), Spezialpflege-Button bräunlich (`FertilizeBrown`).
- **Fälligkeit zählt in lokalen Kalendertagen** (`calendar.rs`): `due_at` ist
  immer der lokale Tagesbeginn (letztes Gießen + N Tage), nie „+ N × 24 h“.
  Sonst wäre eine um 15 Uhr gegossene Pflanze bei der 9-Uhr-Erinnerung noch
  nicht fällig und würde erst am Folgetag gemeldet. Gilt für Gießen, Düngen,
  Special Care, Snooze und Pflegepause. `calendar::due_after`/`start_of_day`/
  `local_date`/`days_overdue` verwenden, nicht `Utc…date_naive()`.
- Snooze („Später gießen"): `plant_snooze(needle, tage)` verschiebt die
  Fälligkeit um **1–10** Tage (`Store::SNOOZE_MIN_DAYS`/`SNOOZE_MAX_DAYS`),
  **ohne** Gieß-Event — `Plant.snoozed_until` ist ein Datum, `due_at` ist
  `max(letztes Gießen + Intervall, snoozed_until)`, `days_overdue` zählt ab
  dem verschobenen Datum. Echtes Gießen (`water`, `plant_record_watering_at`)
  ruft `Store::clear_snooze` auf und startet den Zyklus neu. `refresh_schedules`
  lässt `snoozed_until` unangetastet. In der Liste erscheint der Button nur bei
  Fälligkeit (ID in `dueIds`), `plant_schedule` liefert `snoozed_until` mit.
- Adaptives Intervall (`crates/water-me-core/src/trend.rs`): Der Kern vergleicht
  die **letzten drei** echten Gießabstände (`Store::watering_gaps`, ohne
  Düngen, ohne Doppel-Gießungen am selben Tag) mit `interval_days`. Weichen
  alle drei in dieselbe Richtung ab (≥ 1 Tag), liefert `Store::interval_trend`
  einen Vorschlag; `plant_trends` gibt die Pop-up-Daten (`average_gap_days`,
  `current_effective_days`, `new_effective_days`, `rounded_deviation` …)
  gefiltert um abgelehnte Werte zurück. **Kaufmännisch gerundet** wird immer
  (`f64::round`), nie abgeschnitten.
  Das Basisintervall wird **proportional** angepasst
  (`base * Ø-Abstand / interval_days`), nicht roh um die Tagesdifferenz: im
  Winter ist `interval_days` z. B. 15 bei Basis 7, und „5 Tage früher" darf
  daraus nicht Basis 2 machen. `plant_apply_trend` setzt `base_interval_days`
  neu, rechnet `interval_days` mit dem aktuellen Klima nach, **löscht**
  `trend_dismissed_days` und setzt `trend_baseline_at = jetzt`; ältere
  Gieß-Events zählen dann nicht mehr für den nächsten Vorschlag (sonst würde
  die alte Historie sofort den Gegenvorschlag liefern). `plant_dismiss_trend`
  merkt den abgelehnten Wert in `trend_dismissed_days` — derselbe Vorschlag
  kommt nicht wieder, ein anderer schon. Die App fragt **einmal pro Sitzung**
  (`trendQueue`), bietet die Vorschläge nacheinander an und zeigt im Dialog nur
  die Rust-Zahlen (keine Klimaformel in Kotlin).
- Kopfzeile `title_due` ist immer `"<action_water>: %1$d\n<action_special_care>: %2$d"`
  (zwei Zeilen, Label zuerst, kein „Water Me"). Bei neuen Sprachen aus den
  vorhandenen `action_water`/`action_special_care`-Werten bilden. Gieß-Button
  blau (`WaterBlue`), Spezialpflege-Button bräunlich (`FertilizeBrown`).
- Listen-Kopfzeile minimalistisch halten (`PlantListScreen.kt`): permanent
  sichtbar sind nur **Lupe**, **aktueller Filter** und **Sortier-Pfeil**.
  Lupe klappt das Suchfeld aus (erneutes Tippen schließt und leert `query`),
  der Filter-Chip zeigt `filter_all`, `filter_due`, den Zimmernamen bzw.
  `"<filter_due> · <Zimmer>"` und klappt beim Tippen die verfügbaren Filter
  aus; sortiert wird über einen reinen Pfeil (`↕` Standard, `↑`/`↓` je
  Richtung) mit aufklappbarer Optionsliste. Ein **zweites** Antippen derselben
  Sortier-Option kehrt die Reihenfolge um (`sortReversed`; die beiden
  Intervall-Optionen sind wechselseitig ihre Umkehrung). Filter und Sortierung
  sind nie gleichzeitig ausgeklappt, nur ein Panel zur Zeit.
- „Verbinden" startet auf Android den SAF-Ordner-Picker (kein OAuth-Client
  nötig); der alte OAuth-Pfad bleibt nur im Core/FFI für CLI/Desktop.
- OAuth-Tokens/Client-Secrets niemals in Core, DB, Backups oder Repo; PKCE
  für Public Clients in `water-me-oauth`, Token-Store gehört in die Plattform-App.
- Mehrsprachigkeit (6 volle + 16 UI-only): Deutsch ist kanonisch
  (`catalog.rs`), alle anderen Sprachen = reine Übersetzungsschichten ohne
  Pflegewerte. Neue Art = **zwingend** eine Zeile in `en::EN_CATALOG` UND
  `tier2::NAMES` sowie ein `growth_form()`-Mapping; bei recherchierten Arten
  zusätzlich je eine Zeile in `species_{fr,es,zh,tl}.rs`. Tests:
  `every_species_has_a_complete_english_translation`,
  `all_six_languages_cover_every_species` und
  `tier2_species_prose_covers_all_researched_entries`.
  Android-UI-Texte IMMER über `R.string.*` (`values/` DE + 22 `values-xx/`),
  nie hartcodiert; neue **volle** Sprache = `Language`-Variant + Spalte in
  `tier2::NAMES` + `*_FORMS`-Block + `species_xx.rs` + `values-xx/` +
  `locales_config.xml`; neue **UI-only**-Sprache = `Language::UI_ONLY`-Eintrag
  + `from_code`-Arm + `values-xx/` + `locales_config.xml` (Katalog bleibt EN).
  `configureLanguage()` vor der ersten Katalogabfrage aufrufen.
- Default-Branch ist `master` (nicht `main`).

## Sprache

Dokumentation und CLI-Ausgaben auf Deutsch, Code/Identifier auf Englisch.
Die App-UI und der Katalog sind zusätzlich EN/FR/ES/ZH/TL (siehe oben); die
CLI bleibt bewusst deutsch (kein Sprachwechsel).
