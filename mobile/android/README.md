# Android-App (Gradle-Projekt)

Echtes, kompilierbares Android-Projekt. `gradle assembleDebug` wurde
**erfolgreich ausgeführt** — Ergebnis
`app/build/outputs/apk/debug/app-debug.apk` (~29 MB). Das APK enthält
`libwater_me_ffi.so` für arm64-v8a, armeabi-v7a und x86_64 sowie JNAs
`libjnidispatch.so`.

## Aufbau

| Datei | Zweck |
|---|---|
| `settings.gradle.kts`, `build.gradle.kts`, `gradle.properties` | Gradle 8.11.1, AGP 8.9.3, Kotlin 2.0.20, Compose |
| `app/build.gradle.kts` | `compileSdk 36`, `targetSdk 36`, `minSdk 26`, Dependencies, `bindings/kotlin` als Source-Dir |
| `app/src/main/AndroidManifest.xml` | `INTERNET`, `POST_NOTIFICATIONS`, OAuth-Deep-Link `de.waterme:/oauth2redirect` (optional) |
| `app/src/main/res/values/strings.xml` | Alle 347 UI-Texte auf Deutsch (zugleich Fallback-Sprache) |
| `app/src/main/res/values-{en,fr,es,zh,tl}/` | Alle UI-Texte auf Englisch, Französisch, Spanisch, Chinesisch, Tagalog (volle Sprachen) |
| `app/src/main/res/values-b+fil/strings.xml` | Filipino-Alias (3-Buchstaben-Code braucht `b+`-Syntax) |
| `app/src/main/res/values-{it,nl,pt,pt-rBR,sv,ru,pl,uk,cs,tr,ja,ko,ar,hi,id,vi}/` | 16 UI-only-Sprachen: UI übersetzt, Katalog auf Englisch |
| `app/src/main/res/xml/locales_config.xml` | 23 Locale-Tags für die App-Sprachen-Auswahl ab Android 13 (`android:localeConfig`) |
| `AppLocale.kt` | ISO-Land (Klima), ISO-Sprache (FFI), Monat aus der Geräte-Locale |
| `MainActivity.kt` | Compose-Host, `configureLanguage`, In-App-Sprachwechsel (`attachBaseContext`), Theme-Modus, Deep-Link, First-Run-Onboarding |
| `OnboardingScreen.kt` | Vierseitige Einführung mit eigenen Vektor-Illustrationen, „Überspringen"/„Weiter"/„Loslegen"; erneut aus den Einstellungen aufrufbar |
| `Theme.kt` | Grünes Pflanzen-Theme mit Light/Dark-Scheme und eigener Typografie |
| `SettingsDialog.kt` | Einstellungen: Sprache, Design, Land-Auswahl, USDA-Zone (nur US/CA/AU/CN/RU), Benachrichtigungszeit, Benachrichtigungen, Lichtmessung („Licht messen“ mit Vergleich zu allen Pflanzen), Urlaubsmodus/Pflegepause, Spezialpflege an/aus (nur Gießen vs. Zusatzaufgaben), Pflanzentagebuch an/aus (Default aus, mit Speicher-/Bandbreiten-Hinweis), Pflanzensitter-Export, Startbildschirm-Widget, SAF-Sync-Ordner, Export/Import, Einführung, Version |
| `LightMeterDialog.kt` | Lichtmessung (#18, nur Android): `TYPE_LIGHT`-Sensor ohne neue Berechtigung, 3-s-Mittelwert, Lux + Kategorie (schattig/indirekt hell/hell/direkte Sonne), Bedarfsvergleich und „Lichtstufe übernehmen“; Hinweis bei Geräten ohne Sensor |
| `PlantSitter.kt` | Baut die lokalisierte Pflanzensitter-Liste als A4-PDF (`PdfDocument`/Canvas, Kartenlayout, Pagination, Kopf-/Fußzeile) aus Rust-Daten und formatiert Datumswerte |
| `WaterMeWidget.kt` | Home-Screen-Widget (`AppWidgetProvider`/`RemoteViews`): zeigt fällige Pflanzen oder die nächste fällige Pflanze plus offene Spezialpflege-Aufgaben; Anheften aus den Einstellungen, Aktualisierung nach lokalen Änderungen/Sync/App-Start |
| `PlantDetailDialog.kt` | Schreibgeschützte Detailansicht (Fotoband mit Ausschnitt, Art/Zimmer, Toxizität, Topf/Substrat, Gieß-Empfehlung, Pflegehinweise, Spezialpflege-Aufgaben, letzte Gieß-/Dünge-Daten, „Bearbeiten") plus Einstieg in „Licht messen", den Symptom-Ratgeber und (bei aktivem Tagebuch) ins Pflanzentagebuch |
| `PlantPotFields.kt` | Topf-/Substrat-Felder (Durchmesser, Höhe, Ton/Kunststoff, Drainage, Substrat) + Live-Vorschau der Gießmengen-Empfehlung mit „Gießmenge übernehmen" (Anlegen/Bearbeiten) und vollständige Empfehlung für die Detailansicht (#17) |
| `PlantDiaryDialog.kt` | Pflanzentagebuch (#15): lokalisierte Timeline aus Rust (alle Special-Care- und letzten 5 Gießereignisse, Foto-Einträge) plus Polaroid „Meine Fotos" mit Foto-Galerie (Kamera/Galerie über `PhotoStore`, max. 10 Fotos, Profilfoto zuerst, Löschen mit Bestätigung fürs Profilfoto, anderes Foto als Profilfoto wählen) |
| `SymptomGuideDialog.kt` | Offline-Symptom-Ratgeber (#14): 16 Probleme aus `symptom_guide` (lokalisiert aus Rust), aufklappbar mit Erkennungsmerkmalen, Ursachen, Sofortmaßnahmen und Vorbeugung plus Disclaimer |
| `EditPlantDialog.kt` | Bestehende Pflanze bearbeiten oder (soft) entfernen, Foto ändern/entfernen + ziehbarer Ausschnitt, Zimmer-Vorschläge, Topf/Substrat + Gießmengen-Empfehlung, „Licht messen" mit Übernahme, Einstieg in die Aufgabenverwaltung |
| `SpecialCareDialog.kt` | Fällige Spezialpflege-Aufgaben nacheinander: Anleitung, „Erledigt" oder „Später erinnern" (3 Tage) |
| `SpecialCareTasksDialog.kt` | Aufgabenverwaltung pro Pflanze (Standard- und eigene Aufgaben anlegen, ändern, aktivieren/deaktivieren, entfernen) |
| `SnoozeDialog.kt` | „Später gießen": Fälligkeit um 1–10 Tage verschieben (Chips, ohne Gieß-Event) |
| `TrendDialog.kt` | „Gießintervall anpassen?": zeigt beobachteten Rhythmus und neues Intervall (Zahlen kommen aus Rust) |
| `PlantListScreen.kt` | Pflanzenliste mit Foto-Hintergründen (Ausschnitt aus `photo_focus_x/y`), Minimal-Kopfzeile (Lupe/Kalender/Mehrfachauswahl/Filter-Chip/Sortier-Pfeil), Pflegekalender (7/30 Tage, überfällig/heute, Aufgabenfilter), Sammel-Gießen/-Spezialpflege, FAB, Antippen → Detailansicht, „Gießen"/⏰/„Spezialpflege" (mit Badge), Sync, Einstellungen; ab 600 dp Inhaltsbreite adaptive Kachelansicht (#19) |
| `PlantTile.kt` | Kachel für die Tablet-/Landscape-Ansicht (#19): Foto-Header mit Name/Zimmer/Standort, Auswahlmodus, Tagebuch-Symbol, kompakte Aktionen Gießen/Später/Spezialpflege mit Badge |
| `PlantExtraFields.kt` | Optionale Sammlungsfelder (#20): genauer Standort, Barcode (eingeben/generieren), Preis, Kaufdatum, Tags und Notizen für Anlegen/Bearbeiten sowie Anzeige in der Detailansicht |
| `CollectionStatsDialog.kt` | Statistikübersicht (#20) aus `collection_stats`: Pflanzen/Zimmer/Standorte, fällig/überfällig, Spezialpflege/Düngen, nächste Gießtermine, Preise, Barcodes, Tags, Arten und Kaufdaten |
| `PlantLabels.kt` | Druckfertige A4-Etiketten (#20) als Text (Name + Pflegehinweise) oder QR-Code (ZXing; `de.waterme://plant/<id>` öffnet die Detailansicht direkt in der App) |
| `AddPlantDialog.kt` | Vorschläge, Autofill, Zimmer-Vorschläge, Foto-Wahl (Kamera/Galerie) + ziehbare Vorschau, Topf/Substrat + Gießmengen-Empfehlung, „Licht messen" mit Übernahme, „Zuletzt gegossen", editierbare Werte |
| `PhotoStore.kt` | Foto-Kompression: max. 1600 px, JPEG 82, EXIF-Drehung, Ablage in `filesDir/photos/` |
| `PlantPhoto.kt` | Lädt Fotos als Kartenhintergrund/Vorschau (max. 480 px dekodiert), Ausschnitt-Fokus + ziehbare Vorschau (`PlantPhotoCropPreview`) |
| `res/xml/file_paths.xml` | FileProvider-Pfade für Kamera-Fotos |
| `res/drawable/onboarding_{1..4}.xml` | Eigene Vektor-Illustrationen für das Onboarding |
| `res/layout/widget_water_me.xml`, `res/drawable/widget_background.xml`, `ic_widget_leaf.xml`, `res/xml/water_me_widget_info.xml` | Layout/Design und Provider-Info des Startbildschirm-Widgets |
| `res/values/colors.xml`, `values-night/colors.xml`, `values-night/themes.xml` | Fenster-Hintergrund, Statusleiste und Widget-Farben (hell/dunkel) passend zum Theme |
| `res/mipmap-anydpi-v26/ic_launcher*.xml`, `res/drawable/ic_launcher_{background,foreground,monochrome}.xml` | Adaptives App-Icon (Wassertropfen mit Blatt, eigenes Design, inkl. monochromer Variante für Themed Icons) |
| `WaterMeRepository.kt` | Wrapper um die generierten UniFFI-Bindings (`Dispatchers.IO`) |
| `FolderSync.kt` | SAF-Ordner-Sync: `OpenDocumentTree`, persistierbarer Grant, Snapshots mergen und schreiben, Fotos (`water-me-photo-<hash>.jpg`) hoch-/herunterladen |
| `SnapshotExchange.kt` | Welche Snapshot-Dateien gelesen/geschrieben werden (ohne Android-Abhängigkeit, Tests in `app/src/test`) |
| `OAuthFlow.kt` | PKCE: Chrome Custom Tabs, `state`-Prüfung, Token-Exchange (optional) |
| `TokenStore.kt` | `EncryptedSharedPreferences` + Android Keystore (optional) |
| `WaterMeApplication.kt` | Notification-Channel + WorkManager-Jobs (Sync 6 h, tägliche Erinnerung zur gewählten Uhrzeit) |
| `SyncWorker.kt` | Hintergrund-Sync über den verbundenen SAF-Ordner (No-op ohne Ordner), alle 6 h bzw. alle 15 min, solange Erinnerungen sichtbar sind |
| `DailyReminder.kt` | Einzige Stelle, die die tägliche Erinnerung anlegt; von Alarm und Worker aufgerufen, höchstens einmal pro Tag |
| `ReminderPlan.kt` | Wann erinnert wird und welche Notifications sichtbar bleiben (ohne Android-Abhängigkeit, Tests in `app/src/test`) |
| `ReminderWorker.kt` | WorkManager-Sicherheitsnetz für den Alarm (lokale DB, unabhängig vom Netz) |
| `ReminderAlarm.kt` / `ReminderAlarmReceiver.kt` | Doze-sicherer täglicher Alarm (`setAndAllowWhileIdle`, Selbst-Rearmierung, Wiederherstellung nach Reboot/Update/Zeitänderung) |
| `EventLog.kt` | Lokales, größenbegrenztes Ereignislog (`filesDir/waterme-log.txt`) für Sync-/Foto-Fehler, Abstürze und Erinnerungen; Grundlage für „Bug mit Log melden“ / „Log kopieren“ |
| `DueNotifications.kt` | Baut je fällige Pflanze eine Notification mit Aktionen „Gegossen“/„Später gießen“, gruppiert unter einer Summary, und ergänzt fällige Spezialpflege-Aufgaben (auch für Pflanzen ohne Gießbedarf); merkt sich IDs zum Aufräumen. `post` erinnert, `update` entfernt nur Erledigtes |
| `NotificationActionReceiver.kt` | Führt die Notification-Aktionen im Hintergrund aus (Gießen bzw. 3 Tage Snooze), aktualisiert Notification/Widget und stößt bei verbundenem Ordner einen Sync an |
| `gradlew`, `gradlew.bat`, `gradle/wrapper/` | Eingecheckter Gradle-Wrapper |

## Bauen

```powershell
# Im Repo-Root
. ./scripts/android-env.ps1
./scripts/build-android.ps1          # native .so-Dateien (falls noch nicht gebaut)
./scripts/build-android-app.ps1      # schreibt local.properties + gradle assembleDebug
```

Alternativ im Projektverzeichnis mit dem Wrapper: `gradlew.bat assembleDebug`
(bzw. `./gradlew assembleDebug`).

`local.properties`, `build/`, `.gradle/` und `jniLibs/` sind gitignoriert.
Die generierten Kotlin-Bindings kommen aus `../../bindings/kotlin` und werden
nicht kopiert.

## Sync über SAF-Ordner (Standard)

Es ist **keine OAuth-Client-ID** nötig. „Verbinden" in der Kopfzeile bzw.
„Ordner wählen" in den Einstellungen öffnet den Android-Dateipicker
(`ACTION_OPEN_DOCUMENT_TREE`). Der gewählte Ordner (Google Drive, OneDrive,
Nextcloud, lokal …) wird samt persistierbarem Read/Write-Grant in
`SharedPreferences` gemerkt. Die App merged alle Snapshots im Ordner per
`backup_import` in die lokale DB und schreibt den Stand per `backup_export` in
die eigene Datei `water-me-sync-<id>.json` (Installations-ID in
`noBackupFilesDir/sync-device-id`) sowie, falls etwas Neues dabei ist, in die
gemeinsame Datei `water-me-sync.json`. Beide sind nötig, weil Drive Dateien
eines anderen Geräts ausblenden kann. „Sync" gleicht sofort ab (Spinner +
Snackbar). Auto-Sync pullt beim Start/Resume und schreibt lokale Änderungen
(Gießen, Düngen, Anlegen/Bearbeiten, Snooze, Trend, Einstellungen) gebündelt
~2 s später; `SyncWorker` erledigt dasselbe alle 6 h, solange ein Ordner
verbunden ist. „Trennen" entfernt Grant und Ordnerwahl (die Datei im Ordner
bleibt erhalten).

**Fotos:** Über den Schalter „Fotos mitsynchronisieren" in den Einstellungen
(Standard: an, `KEY_SYNC_PHOTOS`) kopiert der Sync Pflanzenfotos zusätzlich in
den Ordner. Im Export-JSON steht bei `photo_path` dann der relative,
inhaltsadressierte Name `water-me-photo-<sha256-16>.jpg`; die Datei liegt
daneben im selben Ordner. Bereits vorhandene Fotos werden nicht erneut
hochgeladen. Beim Import werden die Namen zurück in lokale Dateien unter
`filesDir/photos/` aufgelöst (fehlende Fotos werden heruntergeladen);
geräte-lokale Pfade ohne Datei werden repariert oder übernommen. Relative
Referenzen bleiben auch bei deaktiviertem Foto-Sync oder fehlender Datei
erhalten und werden nicht aus der geteilten JSON gelöscht. Der Kern-Merge
übernimmt bei gleichem `updated_at` einen nutzbaren aufgelösten Fotopfad,
wenn der lokale Pfad fehlt oder tot ist. Das manuelle Backup-JSON
enthält weiterhin nur Pfade, keine Bilddateien. Schema v8 repariert
außerdem fehlende Special-Care-/Dünge-Baseline-Events (z. B. nach
unvollständigem Sync), damit nicht bei jeder Pflanze sofort der
Spezialpflege-Button erscheint.

## Pflegekalender und Sammelaktionen

Die Kopfzeile schaltet per 📅 zwischen Pflanzenliste und Pflegekalender um.
Der Kalender gruppiert Gießtermine und Spezialpflege-Aufgaben aus
`plant_schedule()` nach lokalem Tag („Überfällig“, „Heute · …“, weitere
Tage), mit Umschaltung 7/30 Tage sowie Filtern nach Zimmer (Filter-Chip) und
Aufgabe (Alle/Gießen/Spezialpflege). Ein Tipp auf einen Eintrag öffnet die
Pflanze, „✓“ markiert die Aufgabe direkt. Über ☐/☑ startet die
Mehrfachauswahl (in Liste und Kalender); die Aktionsleiste wählt alle
sichtbaren Pflanzen aus und markiert die Auswahl gesammelt als gegossen bzw.
erledigt die fällige Spezialpflege (je Pflanze ein append-only Event pro
Aufgabe, danach `refreshSchedules`, Widget-Update und gebündelter Auto-Sync).

## Special Care

Der braune **Spezialpflege**-Button ersetzt den früheren Düngen-Button und
bündelt alle nicht-gießenden Aufgaben: Düngen (aus dem bestehenden
Dünge-Intervall), Blätter abwischen, Besprühen, Drehen, Rückschnitt,
Schädlingskontrolle, Umtopfen (manuell zuzufügen, Default 730 Tage) und frei
definierbare eigene Aufgaben. Die Vorlagen kommen
je nach Art/Wachstumsform aus `catalog/special.rs` (Schema v5 verteilt sie an
bestehende Pflanzen) und sind in den Einstellungen über „Zusätzliche Aufgaben
anzeigen" abschaltbar (reiner Gießmodus; gespeicherte Aufgaben bleiben
erhalten). Ein Badge zeigt die Zahl fälliger Aufgaben; Antippen öffnet
`SpecialCareDialog.kt` mit Anleitung, „Erledigt" und „Später erinnern"
(3 Tage). Nach dem Erledigen rückt die nächste fällige Aufgabe nach.
`SpecialCareTasksDialog.kt` (aus dem Bearbeiten-Dialog) verwaltet die Aufgaben
je Pflanze, die Detailansicht listet sie mit letzter/nächster Fälligkeit.
Erledigungen sind append-only Events (`WateringEvent` mit
`special_care_task_id`/`special_care_kind`) und zählen nicht als Gießen;
Backup und SAF-Sync transportieren Aufgaben und Historie mit.

## Symptom-Ratgeber

In der Pflanzen-Detailansicht öffnet „Symptom-Ratgeber" `SymptomGuideDialog.kt`:
eine rein offline verfügbare Liste von 16 häufigen Hauspflanzen-Problemen
(Gelbe Blätter, braune Spitzen, Welke, Wurzelfäule/Staunässe, Spinnmilben,
Trauermücken, Wollläuse, Schildläuse, Thripse, Blattläuse, Sonnenbrand,
Überdüngung, Nährstoffmangel, lange Triebe, Blattabfall, Knospenabfall).
Jeder Eintrag lässt sich aufklappen und zeigt Erkennungsmerkmale, mögliche
Ursachen, Sofortmaßnahmen und Vorbeugung. Alle Texte und der Disclaimer
(„keine Ferndiagnose") kommen lokalisiert aus Rust (`symptom_guide`); die App
baut keine Diagnose- oder Pflegeformel nach. UI-only-Sprachen sehen den
englischen Ratgeber, die Labels stammen aus `R.string.*` in allen 23
Sprachen.

## Pflanzentagebuch (#15)

In den Einstellungen lässt sich das Pflanzentagebuch aktivieren; es ist
standardmäßig **aus**, weil Fotos zusätzlichen lokalen Speicher und beim
Synchronisieren mehr Speicherplatz und Bandbreite kosten. Der Schalter zeigt
einen entsprechenden Hinweis. Danach trägt jede Pflanze ein kleines
Tagebuch-Symbol 📔 (Liste und Detailansicht), das `PlantDiaryDialog.kt` öffnet.
Der Rust-Kern (`diary.rs`, `plant_diary`) liefert die Timeline aus **allen**
Special-Care-Ereignissen (inklusive Düngen) und den **letzten 5** echten
Gießereignissen sowie Foto-Hinzufügungen, jeweils in der Ich-Perspektive der
Pflanze (DE/EN/FR/ES/ZH/TL, UI-only → EN). Das Polaroid „Meine Fotos“ zeigt
die Galerie: bis zu 10 Fotos pro Pflanze, das Profilfoto steht immer zuerst.
Fotos kommen über Kamera oder Galerie (`PhotoStore`, max. 1600 px / JPEG 82),
lassen sich löschen (beim aktuellen Profilfoto mit Bestätigungswarnung) oder
als neues Profilfoto setzen (das alte Profilfoto bleibt als Tagebuchfoto).
Bestehende Einzelfotos bleiben als Profilfoto erhalten (Schema v6 ergänzt
`Plant.diary_photos`); im Backup/Sync stehen weiterhin nur Pfade, und der
SAF-Sync spiegelt auch Tagebuchfotos inhaltsadressiert, wenn
„Fotos mitsynchronisieren“ an ist. Fehlende Bilddateien werden ohne Absturz
als „Bild nicht verfügbar“ angezeigt.

## Urlaubsmodus / Pflegepause und Pflanzensitter

In den Einstellungen lässt sich eine Pflegepause bis zu einem Rückkehrdatum
planen (`configureCarePause`, gespeichert als `Settings.care_pause_until`,
geräte-lokal und nicht im Backup). Solange der Tag vor dem Rückkehrdatum
liegt, liefern `due()`/`fertilizer_due()`/`special_care_due()` nichts, Erinnerungen bleiben still
und die Liste zeigt keine rote Fälligkeitsmarkierung; ein Banner in der Liste
zeigt die aktive Pause und kann sie direkt beenden. `plant_schedule()` klemmt
während der Pause alle Fälligkeiten auf den Rückkehrtag (Widget: „fällig am
Rückkehrdatum“); am Rückkehrtag erscheinen alle in der Abwesenheit fällig
gewordenen Pflanzen gebündelt. Pflanzen selbst werden nicht angefasst
(`updated_at` bleibt unverändert). Die Pflanzensitter-Liste wird als
gestaltetes A4-PDF (`android.graphics.pdf.PdfDocument`, Pflanzenkarten mit
grünem Header, Seitenumbruch und Seitenzahlen) über den SAF-Picker
(`CreateDocument("application/pdf")`) exportiert.

## Startbildschirm-Widget

In den Einstellungen lässt sich das Widget über „Widget hinzufügen" direkt
anheften (Launcher-Unterstützung vorausgesetzt, sonst erscheint ein Hinweis
auf das Startbildschirm-Menü). Es nutzt ausschließlich die Rust-Daten
(`due()`/`plant_schedule()`) und zeigt die aktuell fälligen Pflanzen (bis zu
drei Namen plus „+N weitere"), andernfalls die Pflanze mit der nächsten
Fälligkeit inklusive Datum sowie offene Spezialpflege-Aufgaben als
Untertitel; ohne Pflanzen einen Hinweis. Ein Tipp öffnet die
App. Aktualisiert wird das Widget nach lokalen Änderungen (über `reload()`),
nach Sync (`SyncWorker`/Auto-Sync), beim App-Start/Resume, durch
`ReminderWorker` sowie periodisch durch den Launcher (`updatePeriodMillis`,
min. 30 min). Die Texte folgen der In-App-Sprache, die Farben dem Hell/Dunkel-
Theme.

## Tablet- und Landscape-Kachelansicht (#19)

Die Pflanzenliste misst die verfügbare Inhaltsbreite mit `BoxWithConstraints`.
Ab **600 dp** (Tablets, Foldables, breite Landscape-Fenster) erscheint statt
der Zeilenliste ein `LazyVerticalGrid` mit `GridCells.Adaptive(260.dp)` –
mehrere Pflanzenkacheln nebeneinander (`PlantTile.kt` mit Foto-Header,
Auswahlmodus, Tagebuch-Symbol sowie Gießen/⏰/Spezialpflege). Auf schmalen
Geräten bleibt die bisherige `LazyColumn` unverändert; die Detailansicht
bleibt bewusst ein Dialog (keine Side-Panel-Aufteilung). `MainActivity`
führt `configChanges` für Orientierung/Größenänderung, damit laufende
Eingaben und Dialogzustände beim Drehen oder Resize erhalten bleiben.

## Sammlung, Zusatzfelder, Statistik, CSV und Etiketten (#20)

In den Einstellungen lässt sich „Zusatzfelder anzeigen“ einschalten (Standard:
aus, geräte-lokal). Dann erscheinen in Anlegen/Bearbeiten/Detail pro Pflanze
genauer Standort, Barcode (frei eingebbar oder per „Generieren“), Preis,
Kaufdatum, Tags und Notizen; die Werte liegen als JSON am `Plant`, werden
gespeichert und über Backup/SAF-Sync mitgenommen. Bei aktivem Schalter zeigt
die Einstellungen den Button „Statistik anzeigen“ (`CollectionStatsDialog`,
Zahlen aus `collection_stats` im Rust-Kern). Unabhängig vom Schalter gibt es
in den Einstellungen druckfertige A4-Etiketten als Text (Name und
Pflegehinweise) oder als QR-Code (`PlantLabels.kt`, 2×4 pro Seite); der
QR-Code enthält `de.waterme://plant/<id>`, und der Intent-Filter in
`AndroidManifest.xml` öffnet damit direkt die Detailansicht. Der CSV-Export
über den SAF-Picker schreibt die aktive Pflanzenliste als UTF-8 mit BOM,
Semikolon und CRLF für Tabellenprogramme.

## Topf, Substrat und Gießempfehlung (#17)

Im Anlegen-/Bearbeiten-Dialog gibt es optionale Felder für Topfdurchmesser und
-höhe, Topfmaterial (Ton/Kunststoff), Drainage (Ja/Nein) und Substrat
(torfhaltig, mineralisch, Kakteensubstrat, Orchideenrinde). Der Rust-Kern
(`watering.rs`, FFI `watering_advice`) berechnet daraus eine Orientierung für
Gießmenge, Gießart und Staunässe-Risiko; die Detailansicht zeigt die
Empfehlung mit Hinweisen, in Anlegen/Bearbeiten kann die Menge per
„Gießmenge übernehmen“ gesetzt werden (bleibt überschreibbar). Alte Pflanzen
ohne Topfdaten zeigen die Art-Standardmenge.

## Lichtmessung (#18)

`LightMeterDialog.kt` misst die Helligkeit am aktuellen Platz über
`SensorManager`/`Sensor.TYPE_LIGHT` – **ohne** neue Manifest-Berechtigung und
ohne Datenübertragung. Der Sensorwert wird rollierend über ca. 3 Sekunden
gemittelt; angezeigt werden aktueller Wert, Mittelwert in Lux und eine grobe
Kategorie (Orientierung, keine kalibrierte Messung):

- `< 250 lx` → Schatten (`low`)
- `250–1.500 lx` → Indirekt hell (`indirect`)
- `1.500–10.000 lx` → Halbschatten/hell (`bright`)
- `≥ 10.000 lx` → Volle Sonne (`direct`)

Erreichbar über die Einstellungen (vergleicht den Messwert mit dem
Lichtbedarf aller Pflanzen), über „Licht messen“ in Anlegen/Bearbeiten und
in der Detailansicht. Dort wird der Messwert mit dem Lichtbedarf der Pflanze
verglichen (zu dunkel / passt / zu viel direktes Licht) und kann per
„Lichtstufe übernehmen“ direkt gesetzt werden. Geräte ohne Lichtsensor
zeigen einen klaren Hinweis; die Lichtstufe bleibt manuell wählbar.

## OAuth / Client-ID (optional)

Der OAuth-Pfad (`OAuthFlow.kt`, `TokenStore.kt`, `water-me-oauth`) bleibt für
optionale Authentifizierung/Desktop erhalten, wird von der Android-UI aber
nicht mehr benötigt. Falls er genutzt wird, kommt die Client-ID zur Build-Zeit
aus einer Gradle-Property oder Umgebungsvariable in `BuildConfig`
(`WATER_ME_GOOGLE_CLIENT_ID`, nie einchecken); ohne Angabe bleibt der
Platzhalter `REPLACE_WITH_GOOGLE_CLIENT_ID`.

## Release / Signing

Signing ist **optional und nie eingecheckt**. Für `assembleRelease` die
folgenden Gradle-Properties oder Umgebungsvariablen setzen:

```
WATER_ME_KEYSTORE=<pfad-zum-.jks>
WATER_ME_KEYSTORE_PASSWORD=...
WATER_ME_KEY_ALIAS=...
WATER_ME_KEY_PASSWORD=...
```

Sind alle vier gesetzt, erzeugt `app/build.gradle.kts` automatisch die
`release`-Signing-Config; ohne sie bleibt das Release-Build unsigniert.
`*.jks`, `*.keystore` und `keystore.properties` sind gitignoriert.

## Konflikte

`MergeReport.conflicts` wird nach einem Sync in der Compose-UI als Karte
angezeigt und kann quittiert werden. Die Merge-Policy behält bei identischem
Zeitstempel immer die lokale Version (kein stiller Datenverlust). Reine
Ableitungen bzw. geräte-lokale Felder (`schedule.interval_days`, `photo_path`,
`diary_photos[].path`) und die von Schema v5 ohne `updated_at`-Änderung
geseedeten Special-Care-Aufgaben lösen keinen Scheinkonflikt aus; der Sync löst
geänderte Fotopfade dabei auf den lokalen Dateinamen mit gleichem Inhalt auf.

## CI

`.github/workflows/android.yml` baut auf Ubuntu das gleiche APK
(manuell auslösbar): `gh workflow run android.yml`. Der schnelle
Rust-CI-Workflow bleibt getrennt in `ci.yml`.

## Status

| Bereich | Stand |
|---|---|
| Gradle-Projekt, Compose-UI, `assembleDebug` | ✅ verifiziert (APK ~29 MB) |
| Generierte Bindings eingebunden (JNA) | ✅ |
| SAF-Ordner-Sync (`FolderSync.kt`, Hintergrund-Sync) | ✅ ohne OAuth-Client-ID |
| Token-Store, OAuth-Deep-Link (optional) | ✅ |
| WorkManager + Notifications, einstellbare Benachrichtigungszeit | ✅ |
| Konflikt-Anzeige / Quittierung | ✅ |
| Release-Signing (opt-in) | ✅ konfiguriert |
| Eigenes Foto direkt beim Hinzufügen (Kamera **oder** Galerie + FileProvider), komprimiert (max. 1600 px / JPEG 82) | ✅ |
| Arten-Vorschläge, Autofill Gießen/Düngen/Pflegehinweise, Land + Monat | ✅ |
| Spezialpflege (`special_care_due`, Badge-Button, Aufgabenverwaltung, eigene Aufgaben) | ✅ |
| Live-Sync der Rust-Provider mit gültigen Tokens (CLI/Desktop) | ⏳ benötigt eigene Credentials |
| Umtopfen als Hinweis in den Pflegehinweisen | ✅ (kein eigenes Feature) |
| Katalog auf 201 Arten erweitert, Toxizitätsfeld + Warnhinweise in Artenauswahl/Detailansicht (#16) | ✅ |
| 4-Jahreszeiten-Profil pro Pflanze, Basisintervall, Saisonprofil im Dialog | ✅ |
| Neuberechnung bei App-Start / Landeswechsel / `onResume` | ✅ |
| Mehrsprachig: 6 volle + 16 UI-only-Sprachen, artspezifische Pflegetexte | ✅ |
| Einstellungen + Pflanzen-Theme (Hell/Dunkel), „Zuletzt gegossen" beim Anlegen | ✅ |
| Bearbeiten/Entfernen, Land-Auswahl, Standort + A/C pro Pflanze, Frost-Hinweise, Umlaute | ✅ |
| „Zuletzt gedüngt", Überfällig rot, Suche über Lupe, Filter-Chip mit aktuellem Zimmer-/Fällig-Filter, Sortier-Pfeil mit aufklappbaren Optionen | ✅ |
| Snooze-Button ⏰ bei Fälligkeit: Fälligkeit 1–10 Tage nach hinten, ohne zu gießen (`Plant.snoozed_until`) | ✅ |
| Adaptiv: nach 3 Gießungen in dieselbe Richtung Pop-up „Intervall von 15 auf 11 Tage?", einmal pro Start | ✅ |
| Benachrichtigungszeit in den Einstellungen wählbar (Default 09:00) | ✅ |
| Gieß-/Düngedaten im Bearbeiten-Dialog, blaue/braune Buttons, 2-zeilige Kopfzeile (`Gießen`/`Spezialpflege`) | ✅ |
| Spezialpflege-Badge nur bei Fälligkeit, Dialog mit Erledigt/3-Tage-Snooze (`special_care_due`, `fertilizer_due_soon`) | ✅ |
| „Fehlende Pflanzen oder Bugs melden" verlinkt auf GitHub Issues | ✅ |
| Zurück/Abbrechen im Anlegen-Dialog fragt bei Eingaben nach (Foto wird mit verworfen) | ✅ |
| Detailansicht beim Antippen, Zimmer-Vorschläge, Foto im Bearbeiten-Dialog ändern/entfernen, ziehbarer Fotoausschnitt (`photo_focus_x/y`) | ✅ |
| Katalog-Übersetzungen für UI-only-Sprachen, weitere Arten / Sprachen | ⏳ offen |
