# Android-App

Die Android-App nutzt den Rust-Kern über die UniFFI-Fassade
`crates/water-me-ffi`. Alle Aufrufe geben JSON-Strings zurück und sind
blocking. Das Gradle-Projekt liegt unter `android/`, die generierten Bindings
unter [`../bindings/`](../bindings/README.md).

## 1. Toolchain (projektlokal, gitignoriert)

JDK 17, Android SDK/NDK r27, Gradle 8.11.1 und cargo-ndk liegen in
`.android-tools/` — Details:
[`../README.md`](../README.md#android-toolchain-projektlokal).

```powershell
./scripts/setup-android.ps1        # einmalig
. ./scripts/android-env.ps1        # Umgebung laden
./scripts/build-android.ps1        # libwater_me_ffi.so für alle ABIs
```

`cargo-ndk` legt die Bibliotheken unter
`android/app/src/main/jniLibs/<abi>/libwater_me_ffi.so` ab (arm64-v8a,
armeabi-v7a, x86_64). Genau diesen Namen sucht JNA.

## 2. Bindings

`bindings/kotlin/` wird vom Gradle-Modul als zusätzliches Source-Dir
eingebunden (siehe [`../bindings/README.md`](../bindings/README.md)).
Nach Änderungen am Rust-Interface: `./scripts/generate-bindings.ps1`.

## 3. APK bauen

```powershell
. ./scripts/android-env.ps1
./scripts/build-android-app.ps1
```

Das Skript schreibt `android/local.properties` (gitignoriert) mit dem
projektlokalen `sdk.dir` und ruft `gradle assembleDebug` auf. Ergebnis:
`android/app/build/outputs/apk/debug/app-debug.apk`.

`android/` enthält: `settings.gradle.kts`, `build.gradle.kts` (AGP 8.9.3,
Kotlin 2.0.20, Compose), `app/build.gradle.kts` (compileSdk 36, targetSdk 36, minSdk 26),
`AndroidManifest.xml`, `MainActivity.kt`, `WaterMeApplication.kt`,
`WaterMeRepository.kt`, `FolderSync.kt`, `OAuthFlow.kt`, `TokenStore.kt`,
`SyncWorker.kt`, `ReminderWorker.kt`, `PhotoStore.kt`, `PlantListScreen.kt`.

## 4. Cloud-Sync über SAF-Ordner (Standard)

Die App synchronisiert **ohne OAuth-Client-ID**: „Verbinden" (oder in den
Einstellungen „Ordner wählen") öffnet den Android-Ordner-Picker
(`ACTION_OPEN_DOCUMENT_TREE`). Der Nutzer wählt einen Ordner in Google Drive,
OneDrive, Nextcloud, lokal oder einem anderen DocumentsProvider; die App
merkt sich den persistierbaren Read/Write-Grant in `SharedPreferences`
(`KEY_SYNC_FOLDER_URI`):

1. alle Snapshots im Ordner lesen → je Datei `backup_import` (Merge,
   Event-Deduplizierung, Konflikte werden gemeldet);
2. `backup_export` in die eigene Datei `water-me-sync-<id>.json` (ID in
   `noBackupFilesDir/sync-device-id`) und, falls etwas Neues dabei ist, in die
   gemeinsame Datei `water-me-sync.json` schreiben.

„Sync" in der Kopfzeile gleicht sofort ab. Zusätzlich zieht die App beim
Start/Resume Änderungen und schiebt lokale Änderungen (Gießen, Düngen,
Anlegen/Bearbeiten, Snooze, Trend, Einstellungen) gebündelt ~2 s später
automatisch in die Datei; `SyncWorker` tut dasselbe alle 6 h, solange ein
Ordner verbunden ist. Kein Server, kein Client-Secret, kein
Google-Cloud-Projekt nötig; die Datei ist in der Cloud sichtbar (nicht
E2E-verschlüsselt).

## 5. OAuth 2.0 PKCE (optional, Rust/CLI)

Krypto und Token-Exchange liegen in Rust (`crates/water-me-oauth`), über FFI
exportiert. Der Android-Standardweg braucht das nicht; der Flow bleibt für
optionale Provider/Desktop-Nutzung verfügbar:

```kotlin
val challenge = JSONObject(oauthBegin("google-drive", clientId, redirectUri))
// auth_url in Chrome Custom Tabs öffnen, ?code= aus dem Deep-Link holen,
// state prüfen, dann:
val token = JSONObject(oauthExchangeCode(provider, clientId, redirectUri,
                                        code, challenge.getString("code_verifier")))
tokenStore.save("google-drive", token.getString("access_token"),
                token.optString("refresh_token", null))
repo.sync("google-drive", token.getString("access_token"))
```

| FFI-Funktion | Zweck |
|---|---|
| `oauthBegin(provider, clientId, redirectUri)` | `auth_url`, `code_verifier`, `state` |
| `oauthExchangeCode(...)` | Code → `OAuthToken` |
| `oauthRefresh(provider, clientId, refreshToken)` | abgelaufenen Token erneuern |

**Public Clients ohne Client Secret** (PKCE, S256). Scopes/Endpunkte:
`crates/water-me-oauth/src/lib.rs`. Tokens werden von der Bibliothek **nicht**
gespeichert; `TokenStore.kt` nutzt `EncryptedSharedPreferences` + Android
Keystore. Für lokale Backups `provider = "local"`, `token = null`; auf Android
ist der SAF-Ordner-Sync der Standardweg.

Der Deep-Link `de.waterme:/oauth2redirect` ist in `AndroidManifest.xml`
registriert und wird von `MainActivity` verarbeitet.

## 6. Hintergrund-Sync & Notifications

`WaterMeApplication.kt` registriert zwei periodische `WorkManager`-Jobs
(solange Erinnerungen sichtbar sind, läuft der Sync zusätzlich alle 15 min):
- **Sync** (6 h, nur bei Netzwerk): `SyncWorker` gleicht über `FolderSync`
  den verbundenen SAF-Ordner ab (No-op, solange keiner verbunden ist).
- **Erinnerung** (täglich zur in den Einstellungen gewählten Uhrzeit,
  Standard 09:00, ohne Netzpflicht): `ReminderAlarm` und als Sicherheitsnetz
  `ReminderWorker` rufen `DailyReminder` auf, das höchstens einmal pro Tag
  Notifications anlegt. Beim Ändern der Uhrzeit werden beide neu geplant; `POST_NOTIFICATIONS` wird ab API 33 zur Laufzeit
  angefragt.

## 7. Threading

Alle FFI-Aufrufe (SQLite, HTTP-Sync, Token-Exchange) blockieren → immer
`Dispatchers.IO` / `WorkManager`, nie den Main-Thread.

## 8. Mehrsprachigkeit (23 Locale-Tags)

`MainActivity` ruft beim Start synchron
`repo.configureLanguage(deviceLanguage(this))` auf (reiner Setter, keine DB-I/O).
Danach liefern `speciesCatalog`, `speciesSuggest`, Autofill und
Fehlermeldungen Text in der aktiven Sprache. `Language::from_code` streift
Region/Skript (`zh-Hans`, `fr-CA`, `fil-PH`, `pt-BR` …); unbekannte Sprachen
fallen auf Deutsch zurück.

**Zwei Stufen:** 6 volle Sprachen (DE/EN/FR/ES/ZH/TL, UI **und** Katalog) und
16 UI-only-Sprachen (IT, NL, PT, PT-BR, SV, RU, PL, UK, CS, TR, JA, KO, AR,
HI, ID, VI): dort ist nur die UI übersetzt, der Katalog fällt auf **Englisch**
zurück (bewusst gemischtsprachig, `Language::UiOnly`). `configureLanguage`
meldet `language`, `catalogue_language`, `supported` und `ui_only` zurück.

Alle 159 UI-Texte liegen in `res/values/strings.xml` (DE, zugleich Fallback)
sowie `values-{en,fr,es,zh,tl}/`, `values-b+fil/` (3-Buchstaben-Code `fil`
braucht die `b+`-Syntax) und 16 weiteren `values-xx/`. Beim ersten Start
zeigt die App ein Onboarding mit vier eigenen, als Vektor gezeichneten
Illustrationen; in den Einstellungen lässt es sich über „Einführung erneut
ansehen“ wieder öffnen.
`res/xml/locales_config.xml` + `android:localeConfig` aktivieren die
App-Sprachen-Auswahl ab Android 13.

Im Rust-Katalog haben DE/EN/FR/ES/ZH/TL vollständige artspezifische
Pflegetexte (`catalog/species_{fr,es,zh,tl}.rs` für die 26 recherchierten +
12 Sonderarten, `catalog/tier2.rs` für den Rest; dokumentierte Stufen in
`docs/PLANT_CARE_RESEARCH.md`). Die enum-Werte (`season`, `water_quality`)
bleiben sprachneutrale Keys und werden erst in `AddPlantDialog.kt` über
`R.string.*` übersetzt. Bestehende Pflanzen behalten ihre beim Anlegen
kopierten (überschreibbaren) Pflegetexte.

## Status

| Bereich | Stand |
|---|---|
| Toolchain, `.so` für 3 ABIs | ✅ verifiziert |
| Gradle-Projekt, `assembleDebug` | ✅ |
| Bindings eingebunden, Compose-UI | ✅ |
| SAF-Ordner-Sync (`FolderSync.kt`, Hintergrund-Sync) | ✅ ohne OAuth-Client-ID |
| Token-Store, OAuth-Deep-Link (optional) | ✅ |
| WorkManager + Notifications, einstellbare Benachrichtigungszeit | ✅ |
| Debug-APK (3 ABIs + JNA) | ✅ |
| Manueller APK-Workflow (android.yml) | ✅ auf GitHub grün, APK-Artefakt |
| Konflikt-UI, opt-in Release-Signing | ✅ |
| WebDAV / S3, E2E-Verschlüsselung (Rust-Seite) | ✅ |
| Arten-Katalog, Autofill (Land + Monat), Foto beim Anlegen, Düngen | ✅ |
| Live-Sync der Rust-Provider mit gültigen Tokens (CLI/Desktop) | ⏳ benötigt eigene Credentials |
| 101 Arten (inkl. Samt-Geldbaum, Zebrakraut-Alias), Umtopf-Hinweise in den Pflegehinweisen | ✅ |
| 4-Jahreszeiten-Profile + Neuberechnung bei Landes-/Monatswechsel | ✅ |
| Mehrsprachig: 6 × UI + Katalog, 16 × UI-only, artspezifische Pflegetexte | ✅ |
| Einstellungen (inkl. Benachrichtigungszeit, Export/Import), Pflanzen-Theme (Hell/Dunkel), Foto-Wahl (komprimiert), „Zuletzt gegossen" | ✅ |
| Pflanzenfotos als Kartenhintergrund + Vorschau in den Dialogen | ✅ |
| Bearbeiten/Entfernen, Land-Auswahl, Umlaute + Guard-Test | ✅ |
| Standort pro Pflanze (drinnen / saisonal / ganzjährig draußen), A/C pro Zimmer, USDA-Zone für US/CA/AU/CN/RU | ✅ |
| Frost-Warnungen aus Winterhärte-Bändern (alle 101 Arten), nicht blockierend | ✅ |
| „Zuletzt gedüngt", Überfällig-Markierung, Suche, Zimmer-Filter, „Nur fällige Pflanzen", Sortierung in einer ausklappbaren Minimal-Kopfzeile | ✅ |
| Snooze (⏰) bei fälligen Pflanzen: 1–10 Tage nach hinten, ohne Gieß-Event | ✅ |
| Adaptives Intervall: drei Gießungen in dieselbe Richtung → Pop-up mit kaufmännisch gerundeter Anpassung | ✅ |
| Benachrichtigungszeit in den Einstellungen wählbar (Default 09:00) | ✅ |
| Gieß-/Düngedaten beim Bearbeiten, `Gießen: N / Düngen: N`, farbige Buttons | ✅ |
| Düngen-Button erst 3 Tage vor Fälligkeit, Zähler passend | ✅ |
| Issues-Link „Fehlende Pflanzen oder Bugs melden" in den Einstellungen | ✅ |
| Zurück/Abbrechen im Anlegen-Dialog fragt bei Eingaben nach (Foto wird mit verworfen) | ✅ |
| Detailansicht beim Antippen (Fotoband, Pflege, letzte Daten, Bearbeiten), Zimmer-Vorschläge, Foto im Bearbeiten-Dialog änderbar, ziehbarer Fotoausschnitt | ✅ |
| Katalog-Übersetzungen für UI-only-Sprachen, weitere Arten / Sprachen | ⏳ offen |
