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

`android/` enthält: `settings.gradle.kts`, `build.gradle.kts` (AGP 8.7.3,
Kotlin 2.0.20, Compose), `app/build.gradle.kts` (compileSdk 35, minSdk 26),
`AndroidManifest.xml`, `MainActivity.kt`, `WaterMeApplication.kt`,
`WaterMeRepository.kt`, `OAuthFlow.kt`, `TokenStore.kt`, `SyncWorker.kt`,
`ReminderWorker.kt`, `PhotoStore.kt`, `PlantListScreen.kt`.

Vor dem ersten echten Cloud-Sync muss
`android/app/src/main/res/values/strings.xml` die eigene OAuth-Client-ID
enthalten (`oauth_client_id_google`).

## 4. OAuth 2.0 PKCE

Krypto und Token-Exchange liegen in Rust (`crates/water-me-oauth`), über FFI
exportiert. Die App übernimmt nur den Browser-Teil und den Token-Speicher:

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
Keystore. Für lokale Backups `provider = "local"`, `token = null`.

Der Deep-Link `de.waterme:/oauth2redirect` ist in `AndroidManifest.xml`
registriert und wird von `MainActivity` verarbeitet.

## 5. Hintergrund-Sync & Notifications

`WaterMeApplication.kt` registriert zwei periodische `WorkManager`-Jobs:
- **Sync** (6 h, nur bei Netzwerk): `SyncWorker` ruft `repo.sync(...)` auf
  `Dispatchers.IO` und erneuert bei Bedarf den Token per `oauthRefresh`.
- **Erinnerung** (täglich zur in den Einstellungen gewählten Uhrzeit,
  Standard 09:00, ohne Netzpflicht): `ReminderWorker` prüft `repo.due()` und
  löst eine Notification aus, wenn Treffer vorliegen. Beim Ändern der Uhrzeit
  wird der Job neu geplant; `POST_NOTIFICATIONS` wird ab API 33 zur Laufzeit
  angefragt.

## 6. Threading

Alle FFI-Aufrufe (SQLite, HTTP-Sync, Token-Exchange) blockieren → immer
`Dispatchers.IO` / `WorkManager`, nie den Main-Thread.

## 7. Mehrsprachigkeit (23 Locale-Tags)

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

Alle 139 UI-Texte liegen in `res/values/strings.xml` (DE, zugleich Fallback)
sowie `values-{en,fr,es,zh,tl}/`, `values-b+fil/` (3-Buchstaben-Code `fil`
braucht die `b+`-Syntax) und 16 weiteren `values-xx/`.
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
| Token-Store, OAuth-Deep-Link | ✅ |
| WorkManager + Notifications, einstellbare Benachrichtigungszeit | ✅ |
| Debug-APK (3 ABIs + JNA) | ✅ |
| Manueller APK-Workflow (android.yml) | ✅ auf GitHub grün, APK-Artefakt |
| Konflikt-UI, opt-in Release-Signing | ✅ |
| WebDAV / S3, E2E-Verschlüsselung (Rust-Seite) | ✅ |
| Arten-Katalog, Autofill (Land + Monat), Foto beim Anlegen, Düngen | ✅ |
| Live-Sync mit gültiger Client-ID/Token | ⏳ benötigt eigene Credentials |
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
