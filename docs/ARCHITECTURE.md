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
| `model` | Domänentypen, Gießplan-/Fälligkeitslogik, Seed-Artenkatalog | serde, chrono, uuid |
| `catalog` | 100 Pflegeprofile (25 einzeln recherchiert, 75 wachstumsform-abgeleitet), Vorschläge, Klima (Land/Monat/Hemisphäre), `Language`/`localized()` + `catalog/en.rs` als Übersetzungsschicht | — |
| `store` | SQLite-Persistenz, Suchen, Fälligkeitsliste, Settings | rusqlite (bundled) |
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
- **Geräteeinstellungen werden nie exportiert** (Geräte-ID, Backup-Pfad,
  Tokens, letzter Sync).

## Datenbankschema (v1)

```
meta(key PK, value)                  -- schema_version, sequence
settings(key PK, value)               -- JSON-Settings, Zeile 'app'
plants(id PK, updated_at, archived, data JSON)
events(id PK, plant_id, occurred_at, data JSON)   -- idx_events_plant_time
species(key PK, updated_at, data JSON)
```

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

Der nächste Plattform-Schritt ist die **App-seitige Verdrahtung** des
fertigen OAuth-PKCE-Flows (Browser, Deep-Link, Token-Store) — siehe unten.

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
`String` (JSON) zurück und nehmen nur `String`, `bool`, `u32`, `Option<…>`.
Damit müssen `DateTime<Utc>`, `Uuid` und die Domänen-Enums nicht über die
FFI-Grenze gemappt werden; Kotlin deserialisiert mit seinen eigenen
JSON-Tools. `WaterMeApp` hält den `Store` in einem `Mutex` und ist damit
thread-safe.

Die Bindings werden im **Library-Mode** aus der kompilierten `cdylib`
erzeugt (`scripts/generate-bindings.*`), sind eingecheckt und werden von den
Beispielprojekten unter `mobile/` konsumiert. Details: `mobile/README.md`.

## Mehrsprachigkeit

**Deutsch ist kanonisch**: `catalog.rs` enthält die recherchierten Pflegedaten,
`catalog/en.rs` nur Übersetzungen. `Language` (`de` / `en`, Default `de`) und
`localized()` tauschen am FFI-Rand ausschließlich **Textfelder** — Artname,
Aliase, `care_notes`, `health_signs`. Alle Zahlenwerte (Intervalle, Mengen,
Saisonfaktoren, Wasserqualität, Licht), das JSON-Schema und das DB-Schema
bleiben unverändert; die CLI bleibt deutsch. Für die 75
wachstumsform-abgeleiteten Einträge liefern 14 übersetzte Gruppentexte
(`en::form_text`) die Pflegehinweise, artspezifische Texte sind
einzeln übersetzt. Fehlt eine Übersetzung, fällt sie auf Deutsch zurück.

`WaterMeApp` hält die Sprache in einem eigenen `Mutex` (Default `de`).
`configureLanguage(code)` ist ein reiner Setter ohne DB-I/O und wird von
`MainActivity` synchron vor dem ersten Composable-Aufruf gesetzt. Danach sind
`speciesCatalog`, `speciesSuggest`, `plantAdd`-Autofill und die
`one_plant`-Fehlermeldungen lokalisiert; `suggest_in` akzeptiert im
Englisch-Modus zusätzlich deutsche Suchbegriffe. Autofill-Texte werden beim
Anlegen als überschreibbare Nutzerdaten in die Pflanze kopiert — ein
späterer Sprachwechsel verändert Bestandspflanzen nicht.

Android: `res/values/strings.xml` (DE, zugleich Fallback) und
`res/values-en/strings.xml` (EN) enthalten alle UI-Texte.
`res/xml/locales_config.xml` + `android:localeConfig` aktivieren die
App-Sprachen-Auswahl ab Android 13. Sprachneutrale Enum-Keys
(`season`, `water_quality`, `light`) aus dem FFI-JSON werden erst in
`AddPlantDialog.kt` über `R.string.*` in Labels übersetzt.

Eine dritte Sprache = neues `Language`-Variant, `catalog/xx.rs`, `values-xx/`
und ein Eintrag in `locales_config.xml` — keine Änderung an Pflegedaten.

## Offene Punkte (Roadmap)

- [x] App-seitige OAuth-Verdrahtung (Browser, Deep-Link, verschlüsselter
      Token-Store) — `TokenStore.kt` + `MainActivity`-Deep-Link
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
- [x] Eigenes Pflanzenfoto direkt beim Hinzufügen, Arten-Vorschläge,
      Autofill (Gießen/Düngen/Pflegehinweise), Land + Monat, Dünge-Erinnerung
      — siehe `docs/PLANT_CARE_RESEARCH.md`
- [x] Katalog auf 100 Arten erweitert (25 einzeln recherchiert, 75 über Wachstumsform-Profile); Umtopfen als Hinweis in den Pflegehinweisen
- [x] 4-Jahreszeiten-Profile pro Pflanze, stabiles Basisintervall,
      automatische Neuberechnung bei Monats-/Landeswechsel (Schema v2)
- [x] Mehrsprachigkeit DE/EN (Android-Ressourcen, `configureLanguage`,
      `catalog/en.rs` als reine Übersetzungsschicht)
- [ ] Weitere Sprachen, saisonale Profile mit Topfgröße/Substrat,
      weitere Arten (Philodendron, Alocasia …)
- [ ] Play-Store-Vorbereitung (Listing, Datenschutz, App-Bundle)
