---
name: Rust Check
description: Run the full Water Me Rust verification suite (fmt, clippy, tests) before a commit or after multi-file changes
---

## When to use

Before committing, before pushing, or after touching several files in `crates/`.
This is the Rust equivalent of a regression suite for this repository.

## Workflow

Run these from the repository root, in order, and fix every failure before
continuing:

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. `cargo build --workspace --release` (optional, only for release work)

## Notes

- `cargo fmt --all` fixes formatting; step 1 only checks it.
- The core crate has **no UI, no async runtime and no HTTP client** on
  purpose. Do not add `tokio`, `reqwest`, UI crates or platform APIs to
  `water-me-core`; network I/O belongs in `water-me-http` via the injected
  `HttpTransport` trait. REST providers live in `water-me-core/src/remote.rs`
  and are tested with `FakeTransport` (no network).
- `rusqlite` uses the `bundled` feature so mobile cross-builds do not need a
  system SQLite. Any schema change must bump `store::SCHEMA_VERSION` and add an
  ordered migration in `Store::migrate`.
- Backups are portable JSON. Bump `backup::BACKUP_SCHEMA_VERSION` only for
  breaking changes; `BackupBundle::validate` rejects newer versions.
- After changing an exported method in `crates/water-me-ffi/src/lib.rs`, run
  `./scripts/generate-bindings.ps1` (or `.sh`) and commit the regenerated
  files under `bindings/`. Keep the FFI surface to primitives + JSON strings.
- OAuth PKCE lives in `water-me-oauth`; never persist tokens or client
  secrets in Rust, the DB, backups or the repo.
- A new cloud service is one `impl CloudProvider` plus a `ProviderKind` variant.
  Never put OAuth tokens or credentials into the core or the repository.
