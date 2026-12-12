# Water Me – Arbeitsanweisungen für Agenten

## Projekt

Rust-Rewrite der Flutter-App *Water Me* (Fork `abertschi/water-me`), als
plattform-unabhängiger Kern für eine spätere Android-/iOS-App. Der
Flutter-Stand liegt auf dem Branch `legacy/flutter`; `master` enthält nur Rust.

## Layout

- `crates/water-me-core` — Bibliothek: `model`, `store` (SQLite), `backup`,
  `cloud`, `sync`. **Kein UI, kein Async-Runtime, keine OS-spezifischen Crates.**
- `crates/water-me-cli` — clap-CLI (`water-me`), Consument des Kerns.
- `docs/ARCHITECTURE.md` — Zielbild Mobile-Bindung, Schema, Merge-Policy.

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
- Neuer Cloud-Dienst = ein `impl CloudProvider` + `ProviderKind`-Variant +
  Registrierung in `create_provider`. Keine Tokens/Credentials in Core oder
  Repo; OAuth gehört in die Plattform-App.
- Tests nutzen `Store::in_memory()` und temporäre Verzeichnisse, niemals die
  echte `water-me.db`.
- Default-Branch ist `master` (nicht `main`).

## Sprache

Dokumentation und CLI-Ausgaben auf Deutsch, Code/Identifier auf Englisch.
