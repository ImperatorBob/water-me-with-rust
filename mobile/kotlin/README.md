# Kotlin / Android Beispiel

`WaterMeRepository.kt` ist ein dünner, plattformneutraler Wrapper um die
generierten UniFFI-Bindings. `build.gradle.kts` ist ein **JVM-Demo-Projekt**,
das sich auf dem Desktop ausführen lässt — für Android wird es angepasst.

Die Android-spezifischen Vorlagen (OAuth-PKCE, Compose-UI, Manifest,
WorkManager) liegen in [`../android/`](../android/README.md).

## JVM-Demo ausführen

Voraussetzung: JDK + Gradle, und die gebaute Native Library.

```powershell
# Im Repo-Root
cargo build -p water-me-ffi
cd mobile/kotlin
gradle run -Djava.library.path=../../target/debug
```

`JNA` lädt `water_me_ffi` → auf Windows `target/debug/water_me_ffi.dll`,
auf Linux `libwater_me_ffi.so`.
Alternativ `-Djna.library.path=...` setzen.

Das `build.gradle.kts` nimmt `../../bindings/kotlin` als zusätzliches
Source-Dir auf, damit die generierte Datei mitkompiliert wird.

## Nach Android übertragen

1. Plugin `kotlin("jvm")` → `com.android.library`, `application` entfernen.
2. JNA als AAR: `implementation("net.java.dev.jna:jna:<version>@aar")`.
3. `jna` in `android.packagingOptions` nicht ausschließen; `org.json` ist
   bereits Teil von Android (Dependency kann entfallen).
4. Die `.so`-Dateien nach `src/main/jniLibs/<abi>/libwater_me_ffi.so` legen
   (siehe [`../README.md`](../README.md#1-native-library-bauen)).
5. `WaterMeRepository` unverändert übernehmen; Aufrufe laufen bereits auf
   `Dispatchers.IO`.
6. `WaterMeApp` hält die SQLite-DB offen — als Singleton/`Hilt`-Scope halten
   und bei Bedarf `close()` aufrufen.

## OAuth / Ordner-Sync

Auf Android ist der SAF-Ordner-Sync der Standardweg (siehe
[`../android/README.md`](../android/README.md)): Der Ordner wird per
`OpenDocumentTree` gewählt; jede Installation schreibt ihren eigenen Snapshot
`water-me-sync-<id>.json` mit dem Ergebnis von `backupExport()`. Zum
Abgleichen alle Snapshots im Ordner per `backupImport(...)` mergen und danach
mit `backupExport()` die eigene Datei schreiben.

Optional bleibt der OAuth-Pfad verfügbar:

```kotlin
// Token kommt aus dem Android-Account-/Credential-Manager, nie in die DB.
repo.sync(provider = "google-drive", token = accessToken)
```

Der PKCE-Flow selbst ist App-Code (Vorlage in `mobile/android/OAuthFlow.kt`).

## Generierte API (Auszug)

| Kotlin | Rust |
|---|---|
| `WaterMeApp(dbPath)` / `WaterMeApp.inMemory()` | Konstruktoren |
| `configureLanguage(code)` | `configure_language` — 6 volle + 16 UI-only-Sprachen; liefert `language`, `catalogue_language`, `supported`, `ui_only` |
| `plantUpdate(needle, …)` / `plantRemove(needle)` | `plant_update` / `plant_remove` (Soft-Delete) |
| `configureAirConditioning(enabled)` | `configure_air_conditioning` — Hitze-Term aus, sofortige Neuberechnung |
| `plantSeedFertilization(needle, date)` | `plant_seed_fertilization` — initiales Dünge-Datum (`JJJJ-MM-TT`) |
| `plantSchedule()` | `plant_schedule` — `due_at`, `days_overdue`, `last_watered_at`, `last_fertilized_at`, `fertilizer_due_soon` |
| `plantRecordWateringAt(needle, date)` | `plant_record_watering_at` — letztes Gießdatum korrigieren (`JJJJ-MM-TT`) |
| `plantList(includeArchived)` | `plant_list` |
| `plantAdd(name, species, room, intervalDays, amountMl, fertilizerDays, photoPath, careNotes, lastWateredAt, lastFertilizedAt)` | `plant_add(NewPlant)` (`lastWateredAt`/`lastFertilizedAt` = `JJJJ-MM-TT`, setzen initiale Gieß-/Dünge-Events; ohne Datum startet der Zyklus heute; Record statt vieler FFI-Argumente) |
| `water(name, amountMl, notes)` | `water` |
| `due()` / `history(needle, limit)` | `due` / `history` |
| `backupExport()` / `backupImport(json)` | `backup_export` / `backup_import` |
| `sync(provider, token)` / `cloudList(...)` / `cloudRestore(...)` | Sync-Engine |
| `WaterMeException` | `WaterMeError` |

Alle Rückgaben sind JSON-Strings — z.B. mit `org.json.JSONArray` oder
`kotlinx.serialization` weiterverarbeiten.
