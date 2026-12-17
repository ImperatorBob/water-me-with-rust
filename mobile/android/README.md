# Android-App (Gradle-Projekt)

Echtes, kompilierbares Android-Projekt. `gradle assembleDebug` wurde
**erfolgreich ausgeführt** — Ergebnis
`app/build/outputs/apk/debug/app-debug.apk` (~29 MB). Das APK enthält
`libwater_me_ffi.so` für arm64-v8a, armeabi-v7a und x86_64 sowie JNAs
`libjnidispatch.so`.

## Aufbau

| Datei | Zweck |
|---|---|
| `settings.gradle.kts`, `build.gradle.kts`, `gradle.properties` | Gradle 8.11.1, AGP 8.7.3, Kotlin 2.0.20, Compose |
| `app/build.gradle.kts` | `compileSdk 35`, `minSdk 26`, Dependencies, `bindings/kotlin` als Source-Dir |
| `app/src/main/AndroidManifest.xml` | `INTERNET`, `POST_NOTIFICATIONS`, OAuth-Deep-Link `de.waterme:/oauth2redirect` |
| `app/src/main/res/values/strings.xml` | Alle 139 UI-Texte auf Deutsch (zugleich Fallback-Sprache) |
| `app/src/main/res/values-{en,fr,es,zh,tl}/` | Alle UI-Texte auf Englisch, Französisch, Spanisch, Chinesisch, Tagalog (volle Sprachen) |
| `app/src/main/res/values-b+fil/strings.xml` | Filipino-Alias (3-Buchstaben-Code braucht `b+`-Syntax) |
| `app/src/main/res/values-{it,nl,pt,pt-rBR,sv,ru,pl,uk,cs,tr,ja,ko,ar,hi,id,vi}/` | 16 UI-only-Sprachen: UI übersetzt, Katalog auf Englisch |
| `app/src/main/res/xml/locales_config.xml` | 23 Locale-Tags für die App-Sprachen-Auswahl ab Android 13 (`android:localeConfig`) |
| `AppLocale.kt` | ISO-Land (Klima), ISO-Sprache (FFI), Monat aus der Geräte-Locale |
| `MainActivity.kt` | Compose-Host, `configureLanguage`, In-App-Sprachwechsel (`attachBaseContext`), Theme-Modus, Deep-Link |
| `Theme.kt` | Grünes Pflanzen-Theme mit Light/Dark-Scheme und eigener Typografie |
| `SettingsDialog.kt` | Einstellungen: Sprache, Design, Land-Auswahl, USDA-Zone (nur US/CA/AU/CN/RU), Benachrichtigungszeit, Benachrichtigungen, Export/Import, OAuth-Status, Version |
| `PlantDetailDialog.kt` | Schreibgeschützte Detailansicht (Fotoband mit Ausschnitt, Art/Zimmer, Pflegehinweise, letzte Gieß-/Dünge-Daten, „Bearbeiten") |
| `EditPlantDialog.kt` | Bestehende Pflanze bearbeiten oder (soft) entfernen, Foto ändern/entfernen + ziehbarer Ausschnitt, Zimmer-Vorschläge |
| `SnoozeDialog.kt` | „Später gießen": Fälligkeit um 1–10 Tage verschieben (Chips, ohne Gieß-Event) |
| `TrendDialog.kt` | „Gießintervall anpassen?": zeigt beobachteten Rhythmus und neues Intervall (Zahlen kommen aus Rust) |
| `PlantListScreen.kt` | Pflanzenliste mit Foto-Hintergründen (Ausschnitt aus `photo_focus_x/y`), Minimal-Kopfzeile (Lupe/Filter-Chip/Sortier-Pfeil), FAB, Antippen → Detailansicht, „Gießen"/⏰/„Düngen", Sync, Einstellungen |
| `AddPlantDialog.kt` | Vorschläge, Autofill, Zimmer-Vorschläge, Foto-Wahl (Kamera/Galerie) + ziehbare Vorschau, „Zuletzt gegossen", editierbare Werte |
| `PhotoStore.kt` | Foto-Kompression: max. 1600 px, JPEG 82, EXIF-Drehung, Ablage in `filesDir/photos/` |
| `PlantPhoto.kt` | Lädt Fotos als Kartenhintergrund/Vorschau (max. 480 px dekodiert), Ausschnitt-Fokus + ziehbare Vorschau (`PlantPhotoCropPreview`) |
| `res/xml/file_paths.xml` | FileProvider-Pfade für Kamera-Fotos |
| `res/values/colors.xml`, `values-night/themes.xml` | Fenster-Hintergrund und Statusleiste passend zum Theme |
| `WaterMeRepository.kt` | Wrapper um die generierten UniFFI-Bindings (`Dispatchers.IO`) |
| `OAuthFlow.kt` | PKCE: Chrome Custom Tabs, `state`-Prüfung, Token-Exchange |
| `TokenStore.kt` | `EncryptedSharedPreferences` + Android Keystore |
| `WaterMeApplication.kt` | Notification-Channel + WorkManager-Jobs (Sync 6 h, tägliche Erinnerung zur gewählten Uhrzeit) |
| `SyncWorker.kt` | Hintergrund-Sync + Token-Refresh |
| `ReminderWorker.kt` | Tägliche Fälligkeits-Notification (lokale DB, unabhängig vom Netz) |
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

## OAuth / Client-ID

Die Client-ID wird **nicht eingecheckt**. Sie kommt zur Build-Zeit aus einer
Gradle-Property oder einer Umgebungsvariable in `BuildConfig`:

```powershell
$env:WATER_ME_GOOGLE_CLIENT_ID = "<deine-client-id>"
./scripts/build-android-app.ps1

# oder als Gradle-Property
cd mobile/android
gradlew.bat assembleDebug -PWATER_ME_GOOGLE_CLIENT_ID=<deine-client-id>
```

Ohne Angabe bleibt der Platzhalter `REPLACE_WITH_GOOGLE_CLIENT_ID`. Zusätzlich
`de.waterme:/oauth2redirect` in der Provider-Konsole registrieren. Ohne
gültige ID funktioniert der lokale Sync (`provider = "local"`) trotzdem.
Der CI-Workflow liest die ID optional aus dem Secret
`WATER_ME_GOOGLE_CLIENT_ID`.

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
Zeitstempel immer die lokale Version (kein stiller Datenverlust).

## CI

`.github/workflows/android.yml` baut auf Ubuntu das gleiche APK
(manuell auslösbar): `gh workflow run android.yml`. Der schnelle
Rust-CI-Workflow bleibt getrennt in `ci.yml`.

## Status

| Bereich | Stand |
|---|---|
| Gradle-Projekt, Compose-UI, `assembleDebug` | ✅ verifiziert (APK ~29 MB) |
| Generierte Bindings eingebunden (JNA) | ✅ |
| Token-Store, OAuth-Deep-Link | ✅ |
| WorkManager + Notifications, einstellbare Benachrichtigungszeit | ✅ |
| Konflikt-Anzeige / Quittierung | ✅ |
| Release-Signing (opt-in) | ✅ konfiguriert |
| Eigenes Foto direkt beim Hinzufügen (Kamera **oder** Galerie + FileProvider), komprimiert (max. 1600 px / JPEG 82) | ✅ |
| Arten-Vorschläge, Autofill Gießen/Düngen/Pflegehinweise, Land + Monat | ✅ |
| Dünge-Erinnerung (`fertilizer_due`, „Düngen"-Button) | ✅ |
| Live-Sync mit gültiger Client-ID/Token | ⏳ benötigt eigene Credentials |
| Umtopfen als Hinweis in den Pflegehinweisen | ✅ (kein eigenes Feature) |
| Katalog auf 101 Arten erweitert (Samt-Geldbaum, Zebrakraut-Alias) | ✅ |
| 4-Jahreszeiten-Profil pro Pflanze, Basisintervall, Saisonprofil im Dialog | ✅ |
| Neuberechnung bei App-Start / Landeswechsel / `onResume` | ✅ |
| Mehrsprachig: 6 volle + 16 UI-only-Sprachen, artspezifische Pflegetexte | ✅ |
| Einstellungen + Pflanzen-Theme (Hell/Dunkel), „Zuletzt gegossen" beim Anlegen | ✅ |
| Bearbeiten/Entfernen, Land-Auswahl, Standort + A/C pro Pflanze, Frost-Hinweise, Umlaute, OAuth-Guard | ✅ |
| „Zuletzt gedüngt", Überfällig rot, Suche über Lupe, Filter-Chip mit aktuellem Zimmer-/Fällig-Filter, Sortier-Pfeil mit aufklappbaren Optionen | ✅ |
| Snooze-Button ⏰ bei Fälligkeit: Fälligkeit 1–10 Tage nach hinten, ohne zu gießen (`Plant.snoozed_until`) | ✅ |
| Adaptiv: nach 3 Gießungen in dieselbe Richtung Pop-up „Intervall von 15 auf 11 Tage?", einmal pro Start | ✅ |
| Benachrichtigungszeit in den Einstellungen wählbar (Default 09:00) | ✅ |
| Gieß-/Düngedaten im Bearbeiten-Dialog, blaue/braune Buttons, 2-zeilige Kopfzeile | ✅ |
| Düngen-Button nur 3 Tage vor Fälligkeit (`fertilizer_due_soon`) | ✅ |
| „Fehlende Pflanzen oder Bugs melden" verlinkt auf GitHub Issues | ✅ |
| Zurück/Abbrechen im Anlegen-Dialog fragt bei Eingaben nach (Foto wird mit verworfen) | ✅ |
| Detailansicht beim Antippen, Zimmer-Vorschläge, Foto im Bearbeiten-Dialog ändern/entfernen, ziehbarer Fotoausschnitt (`photo_focus_x/y`) | ✅ |
| Katalog-Übersetzungen für UI-only-Sprachen, weitere Arten / Sprachen | ⏳ offen |
