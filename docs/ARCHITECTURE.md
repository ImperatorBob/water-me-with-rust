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
| `cloud` | `CloudProvider`-Trait, Provider-Registry, lokaler Provider, Drive-Gerüst | std::fs |
| `sync` | Orchestrierung: backup / restore / sync / Retention | backup + cloud |
| CLI | clap-Frontend, Mensch-Ausgabe | core + anyhow |

### Design-Entscheidungen

- **JSON-Spalten in SQLite.** Modelländerungen brauchen keine
  `ALTER TABLE`-Migrationen; `Store::migrate` enthält nur die
  Versionsnummer und einen Platz für geordnete Migrationen. Indizes liegen auf
  den Extraktionsspalten (`updated_at`, `archived`, `plant_id`, `occurred_at`).
  `json_extract` stammt aus dem bundled SQLite.
- **`Connection`-Methoden nutzen `&self`.** Der Store ist damit ohne
  `&mut`-Plumbings und ohne Mutex von FFI/Callbacks nutzbar.
- **Synchroner `CloudProvider`-Trait.** OAuth und Netzwerk gehören auf die
  Plattform; die App ruft Sync auf einem Hintergrund-Thread auf und injiziert
  Tokens. Ein späterer async Transport kann hinter einer blockierenden
  Fassade denselben Trait implementieren. Kein Token wird im Core oder Repo
  gespeichert (`GoogleDriveConfig` ist flüchtig).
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
   `is_available()`).
2. Einen Typ mit `impl CloudProvider` schreiben:
   `list_backups`, `upload`, `download`, `delete`.
3. In `create_provider` registrieren.
4. Tests: `LocalFolderProvider`-Tests als Vorlage nehmen; mindestens
   Upload → List → Download → Delete prüfen.

Für Google Drive liegen die Endpunkte bereits in `cloud::google_drive`
(`API_BASE`, `UPLOAD_BASE`, `OAUTH_SCOPES`, `LIST_FILES`, `UPLOAD_FILE`,
`DOWNLOAD_FILE`, `DELETE_FILE`). Der nächste Schritt ist ein
OAuth-2.0-PKCE-Flow in der App plus ein HTTP-Adapter, der den Bearer-Token
in `GoogleDriveConfig.access_token` einspeist.

## Offene Punkte (Roadmap)

- [ ] HTTP/OAuth-Adapter für Google Drive (und danach Dropbox, OneDrive,
      WebDAV, S3)
- [ ] UniFFI-Bindings + Kotlin/Swift-Beispielprojekte
- [ ] Notifications / Hintergrund-Sync je Plattform
- [ ] Fotos, Dünger-/Umtopf-Erinnerungen, saisonale Profile pro Pflanze
- [ ] Konflikt-Auflösungs-UI (aktuell: Konflikte werden nur gemeldet)
- [ ] Verschlüsselung der Backups vor dem Upload (E2E)
