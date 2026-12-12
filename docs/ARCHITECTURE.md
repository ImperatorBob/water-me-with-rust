# Architektur

## Zielbild

```
┌──────────────────────────────┐  ┌──────────────────────────────┐
│ Android (Kotlin / Compose)  │  │ iOS (Swift / SwiftUI)        │
│  • OAuth (Drive, Dropbox…)   │  │  • OAuth (Drive, Dropbox…)   │
│  • Notifications / WorkMgr   │  │  • Notifications / BGTask    │
└──────────────┬───────────────┘  └──────────────┬───────────────┘
               │  UniFFI / FFI (geplant)         │
               └──────────────┬───────────────────┘
                            ▼
                ┌────────────────────────┐
                │    water-me-core       │  ← dieses Repo, heute
                │  model/store/backup/  │
                │  cloud/sync           │
                └───────────┬────────────┘
                            ▼
                ┌────────────────────────┐
                │  SQLite (bundled)     │
                │  + BackupBundle JSON  │
                └────────────────────────┘
```

`water-me-core` hat bewusst **kein UI, keinen Async-Runtime, keine
plattformspezifischen Abhängigkeiten**. Das hält die Bibliothek für Android
(NDK) und iOS cross-kompilierbar und über eine dünne FFI-Schicht
(z.B. [UniFFI](https://mozilla.github.io/uniffi-rs/)) anbindbar. Die
`water-me`-CLI ist nur der erste Consument und gleichzeitig Integrations-test.

## Schichten

| Modul | Verantwortung | Abhängigkeiten |
|---|---|---|
| `model` | Domänentypen, Gießplan-/Fälligkeitslogik, Seed-Artenkatalog | serde, chrono, uuid |
| `store` | SQLite-Persistenz, Suchen, Fälligkeitsliste, Settings | rusqlite (bundled) |
| `backup` | portables `BackupBundle`, Validierung, Merge-Policy | serde_json |
| `cloud` | `CloudProvider`/`HttpTransport`-Traits, Registry, `LocalFolderProvider`, `CloudCredentials` | std::fs |
| `remote` | echte REST-Provider: Google Drive, Dropbox, OneDrive | `HttpTransport` (injiziert) |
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
Code zurückgeben, Token verschlüsselt in Keystore/Keychain ablegen. Über die
FFI exportiert als `oauthBegin`, `oauthExchangeCode`, `oauthRefresh`;
Vorlagen unter `mobile/android/OAuthFlow.kt` und
`mobile/swift/Sources/WaterMeExample/OAuthFlow.swift`.

## Mobile-Bindung

`water-me-ffi` ist eine **JSON-Fassade**: alle exportierten Methoden geben
`String` (JSON) zurück und nehmen nur `String`, `bool`, `u32`, `Option<…>`.
Damit müssen `DateTime<Utc>`, `Uuid` und die Domänen-Enums nicht über die
FFI-Grenze gemappt werden; Kotlin/Swift deserialisieren mit ihren eigenen
JSON-Tools. `WaterMeApp` hält den `Store` in einem `Mutex` und ist damit
thread-safe.

Die Bindings werden im **Library-Mode** aus der kompilierten `cdylib`
erzeugt (`scripts/generate-bindings.*`), sind eingecheckt und werden von den
Beispielprojekten unter `mobile/` konsumiert. Details: `mobile/README.md`.

## Offene Punkte (Roadmap)

- [ ] App-seitige OAuth-Verdrahtung (Browser, Deep-Link, verschlüsselter
      Token-Store); die Rust-/FFI-Seite ist fertig
- [ ] Echte Android-/iOS-App mit UI, Notifications und Hintergrund-Sync
      (aktuell nur Integrationstemplates unter `mobile/`, nicht kompiliert)
- [ ] WebDAV (PROPFIND/XML) und S3-kompatible Provider (SigV4-Signierung)
- [ ] Fotos, Dünger-/Umtopf-Erinnerungen, saisonale Profile pro Pflanze
- [ ] Konflikt-Auflösungs-UI (aktuell: Konflikte werden nur gemeldet)
- [ ] Verschlüsselung der Backups vor dem Upload (E2E)
