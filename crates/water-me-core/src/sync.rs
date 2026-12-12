use crate::backup::{export_bundle, import_bundle, BackupBundle, MergeReport};
use crate::cloud::{CloudProvider, RemoteBackup};
use crate::error::{Error, Result};
use crate::store::Store;
use chrono::Utc;
use serde::Serialize;

/// How many remote snapshots to retain (newest first).
pub const KEEP_BACKUPS: usize = 10;

#[derive(Debug, Clone, Serialize)]
pub struct SyncReport {
    pub provider: String,
    pub pulled_from: Option<String>,
    pub pushed_to: Option<String>,
    pub merge: MergeReport,
}

/// Provider-agnostic backup / restore / two-way sync orchestration.
///
/// `sync()` = pull newest remote snapshot → merge → push the merged state.
/// The merge policy lives in [`crate::backup::import_bundle`].
pub struct SyncEngine<'a> {
    store: &'a Store,
    provider: &'a dyn CloudProvider,
}

impl<'a> SyncEngine<'a> {
    pub fn new(store: &'a Store, provider: &'a dyn CloudProvider) -> Self {
        Self { store, provider }
    }

    /// Export the current state and upload it as a new snapshot.
    pub fn backup(&self) -> Result<SyncReport> {
        let pushed_to = Some(self.push()?);
        Ok(SyncReport {
            provider: self.provider.id().to_string(),
            pulled_from: None,
            pushed_to,
            merge: MergeReport::default(),
        })
    }

    /// Download the newest remote snapshot and merge it into the local store.
    pub fn restore_latest(&self) -> Result<SyncReport> {
        let latest = self.latest()?;
        let merge = self.pull(&latest)?;
        Ok(SyncReport {
            provider: self.provider.id().to_string(),
            pulled_from: Some(latest.id),
            pushed_to: None,
            merge,
        })
    }

    /// Full two-way sync: pull, merge, push the merged result, prune old
    /// snapshots and record the sync timestamp.
    pub fn sync(&self) -> Result<SyncReport> {
        let existing = self.provider.list_backups()?;

        let (pulled_from, merge) = match existing.first() {
            Some(latest) => (Some(latest.id.clone()), self.pull(latest)?),
            None => (None, MergeReport::default()),
        };

        let pushed_to = Some(self.push()?);
        self.prune(&existing)?;

        let mut settings = self.store.settings()?;
        settings.last_sync_at = Some(Utc::now());
        settings.preferred_provider = Some(self.provider.id().to_string());
        self.store.set_settings(&settings)?;

        Ok(SyncReport {
            provider: self.provider.id().to_string(),
            pulled_from,
            pushed_to,
            merge,
        })
    }

    fn push(&self) -> Result<String> {
        let bundle = export_bundle(self.store)?;
        let name = format!(
            "water-me-{}-{:06}.json",
            bundle.exported_at.format("%Y%m%dT%H%M%SZ"),
            bundle.sequence
        );
        Ok(self
            .provider
            .upload(&name, bundle.to_json()?.as_bytes())?
            .id)
    }

    fn pull(&self, remote: &RemoteBackup) -> Result<MergeReport> {
        let bytes = self.provider.download(&remote.id)?;
        let text = std::str::from_utf8(&bytes)
            .map_err(|e| Error::Backup(format!("remote backup is not UTF-8: {e}")))?;
        let bundle = BackupBundle::from_json(text)?;
        import_bundle(self.store, &bundle)
    }

    fn latest(&self) -> Result<RemoteBackup> {
        self.provider
            .list_backups()?
            .into_iter()
            .next()
            .ok_or_else(|| Error::NotFound("no remote backups found".to_string()))
    }

    fn prune(&self, existing: &[RemoteBackup]) -> Result<()> {
        for stale in existing.iter().skip(KEEP_BACKUPS.saturating_sub(1)) {
            // Retention is best-effort: a failed delete must not fail the sync.
            let _ = self.provider.delete(&stale.id);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud::LocalFolderProvider;
    use crate::model::{Plant, WateringEvent};

    fn temp_dir() -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("water-me-sync-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn sync_round_trip_between_two_devices() {
        let dir = temp_dir();
        let provider = LocalFolderProvider::new(dir.clone()).unwrap();

        // Device A: create a plant and a watering event, then sync.
        let a = Store::in_memory().unwrap();
        let plant = Plant::new("Monstera");
        a.upsert_plant(&plant).unwrap();
        a.add_event(&WateringEvent::new(plant.id, 400)).unwrap();
        let first = SyncEngine::new(&a, &provider).sync().unwrap();
        assert!(first.pushed_to.is_some());
        assert!(first.pulled_from.is_none());

        // Device B: sync pulls A's data and pushes the merged state back.
        let b = Store::in_memory().unwrap();
        let report = SyncEngine::new(&b, &provider).sync().unwrap();
        assert!(report.pulled_from.is_some());
        assert_eq!(report.merge.plants_added, 1);
        assert_eq!(report.merge.events_added, 1);
        assert_eq!(b.plants(false).unwrap().len(), 1);
        assert_eq!(b.all_events().unwrap().len(), 1);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn restore_latest_without_backups_fails_cleanly() {
        let dir = temp_dir();
        let provider = LocalFolderProvider::new(dir.clone()).unwrap();
        let store = Store::in_memory().unwrap();
        assert!(matches!(
            SyncEngine::new(&store, &provider).restore_latest(),
            Err(Error::NotFound(_))
        ));
        std::fs::remove_dir_all(&dir).ok();
    }
}
