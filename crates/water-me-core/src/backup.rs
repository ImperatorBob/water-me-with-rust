use crate::error::{Error, Result};
use crate::model::{Plant, SpeciesProfile, WateringEvent};
use crate::store::Store;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const BACKUP_FORMAT: &str = "water-me/backup";
/// Bump only for breaking changes; `validate` rejects bundles from newer
/// versions instead of silently dropping data.
pub const BACKUP_SCHEMA_VERSION: u32 = 1;
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Portable, human-readable JSON snapshot. Device-local `Settings` are
/// deliberately NOT part of the bundle (device id, paths, tokens stay local).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupBundle {
    pub format: String,
    pub schema_version: u32,
    pub exported_at: DateTime<Utc>,
    pub device_id: String,
    pub sequence: u64,
    pub app_version: String,
    pub plants: Vec<Plant>,
    pub events: Vec<WateringEvent>,
    pub species: Vec<SpeciesProfile>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MergeReport {
    pub plants_added: usize,
    pub plants_updated: usize,
    pub plants_unchanged: usize,
    pub events_added: usize,
    pub events_duplicate: usize,
    pub species_added: usize,
    pub species_updated: usize,
    pub species_unchanged: usize,
    pub conflicts: Vec<ConflictNote>,
}

impl MergeReport {
    pub fn total_changes(&self) -> usize {
        self.plants_added
            + self.plants_updated
            + self.events_added
            + self.species_added
            + self.species_updated
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictNote {
    pub entity: String,
    pub id: String,
    pub detail: String,
}

impl BackupBundle {
    pub fn validate(&self) -> Result<()> {
        if self.format != BACKUP_FORMAT {
            return Err(Error::Backup(format!(
                "unexpected backup format '{}'",
                self.format
            )));
        }
        if self.schema_version > BACKUP_SCHEMA_VERSION {
            return Err(Error::UnsupportedBackup {
                found: self.schema_version,
                max: BACKUP_SCHEMA_VERSION,
            });
        }
        Ok(())
    }

    pub fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn from_json(json: &str) -> Result<Self> {
        let bundle: Self = serde_json::from_str(json)?;
        bundle.validate()?;
        Ok(bundle)
    }
}

fn same<T: Serialize>(a: &T, b: &T) -> bool {
    serde_json::to_value(a).ok() == serde_json::to_value(b).ok()
}

/// Whether two plants with the same `updated_at` are equivalent for sync
/// purposes even though their serialized form differs. A few fields are
/// device-local or derived locally without bumping `updated_at`:
///
/// - `schedule.interval_days` is recomputed on every open (month/country
///   change) by `refresh_schedules`;
/// - `photo_path` and `diary_photos[].path` are device-local absolute paths
///   (the sync layer rewrites them to content-addressed names on export and
///   back on import);
/// - schema v5 seeds catalogue special-care tasks without touching
///   `updated_at`, so a pre-v5 sync file has the same timestamp but an empty
///   task list.
///
/// Such differences are not user-edit conflicts; keeping the local row and
/// exporting it on the next sync converges both devices.
fn equivalent_at_same_timestamp(local: &Plant, remote: &Plant) -> bool {
    if same(local, remote) {
        return true;
    }
    let mut adjusted = remote.clone();
    adjusted.schedule.interval_days = local.schedule.interval_days;
    adjusted.photo_path = local.photo_path.clone();
    for photo in &mut adjusted.diary_photos {
        if let Some(local_photo) = local
            .diary_photos
            .iter()
            .find(|candidate| candidate.id == photo.id)
        {
            photo.path = local_photo.path.clone();
        }
    }
    if same(local, &adjusted) {
        return true;
    }
    if remote.special_care_tasks.is_empty() && !local.special_care_tasks.is_empty() {
        adjusted.special_care_tasks = local.special_care_tasks.clone();
        if same(local, &adjusted) {
            return true;
        }
    }
    false
}

fn path_is_file(path: Option<&str>) -> bool {
    path.map(str::trim)
        .filter(|path| !path.is_empty())
        .is_some_and(|path| Path::new(path).is_file())
}

/// Adopt device-local photo references from the incoming resolved bundle when
/// the local plant has no usable file for them (e.g. after a sync from a
/// device whose absolute paths did not exist here, or a previous sync/import
/// that cleared the path). The incoming bundle was already translated by the
/// sync layer, so its paths are valid on this device when they point to an
/// existing file. A valid local path always wins to avoid sync churn.
fn adopt_incoming_photo_paths(local: &Plant, remote: &Plant) -> Option<Plant> {
    let mut updated = local.clone();
    let mut changed = false;
    if !path_is_file(updated.photo_path.as_deref()) && path_is_file(remote.photo_path.as_deref()) {
        updated.photo_path = remote.photo_path.clone();
        changed = true;
    }
    for remote_photo in &remote.diary_photos {
        let Some(local_photo) = updated
            .diary_photos
            .iter_mut()
            .find(|photo| photo.id == remote_photo.id)
        else {
            continue;
        };
        if !path_is_file(local_photo.path.as_deref()) && path_is_file(remote_photo.path.as_deref())
        {
            local_photo.path = remote_photo.path.clone();
            changed = true;
        }
    }
    changed.then_some(updated)
}

pub fn export_bundle(store: &Store) -> Result<BackupBundle> {
    let settings = store.settings()?;
    Ok(BackupBundle {
        format: BACKUP_FORMAT.to_string(),
        schema_version: BACKUP_SCHEMA_VERSION,
        exported_at: Utc::now(),
        device_id: settings.device_id,
        sequence: store.bump_sequence()?,
        app_version: APP_VERSION.to_string(),
        plants: store.all_plants()?,
        events: store.all_events()?,
        species: store.species()?,
    })
}

/// Merge a remote bundle into the local store.
///
/// Merge policy (documented, deterministic and testable):
/// - **Events** are append-only and de-duplicated by UUID.
/// - **Plants / species** use last-write-wins on `updated_at`; callers must
///   invoke `Plant::touch()` after edits.
/// - Equal timestamps with different content are recorded as conflicts and the
///   local version is kept (never silently discard local edits).
pub fn import_bundle(store: &Store, bundle: &BackupBundle) -> Result<MergeReport> {
    bundle.validate()?;
    let mut report = MergeReport::default();

    for remote in &bundle.species {
        match store.species_by_key(&remote.key)? {
            None => {
                store.upsert_species(remote)?;
                report.species_added += 1;
            }
            Some(local) => {
                if remote.updated_at > local.updated_at {
                    store.upsert_species(remote)?;
                    report.species_updated += 1;
                } else if remote.updated_at == local.updated_at && !same(remote, &local) {
                    report.conflicts.push(ConflictNote {
                        entity: "species".to_string(),
                        id: remote.key.clone(),
                        detail: "same timestamp but different content; kept local".to_string(),
                    });
                    report.species_unchanged += 1;
                } else {
                    report.species_unchanged += 1;
                }
            }
        }
    }

    for remote in &bundle.plants {
        match store.plant(remote.id)? {
            None => {
                store.upsert_plant(remote)?;
                report.plants_added += 1;
            }
            Some(local) => {
                if remote.updated_at > local.updated_at {
                    store.upsert_plant(remote)?;
                    report.plants_updated += 1;
                } else if remote.updated_at == local.updated_at
                    && !equivalent_at_same_timestamp(&local, remote)
                {
                    report.conflicts.push(ConflictNote {
                        entity: "plant".to_string(),
                        id: remote.id.to_string(),
                        detail: "same timestamp but different content; kept local".to_string(),
                    });
                    report.plants_unchanged += 1;
                } else {
                    // Same timestamp and equivalent content: still adopt a
                    // usable device-local photo path from the resolved
                    // incoming bundle when the local reference is missing or
                    // dead. Without this, downloaded photos would sit in the
                    // cache while the plant keeps pointing at nothing.
                    if let Some(updated) = adopt_incoming_photo_paths(&local, remote) {
                        store.upsert_plant(&updated)?;
                    }
                    report.plants_unchanged += 1;
                }
            }
        }
    }

    for event in &bundle.events {
        if store.event_exists(event.id)? {
            report.events_duplicate += 1;
        } else {
            store.add_event(event)?;
            report.events_added += 1;
        }
    }

    // A bundle that carries Special Care definitions (or a fertilizing
    // interval) but lacks the matching seeded baseline events would make
    // every task appear due immediately on this device. Repair deterministic
    // baselines once the bundle's events are merged; the operation is
    // idempotent and never touches `updated_at`.
    store.repair_missing_care_baselines(Utc::now())?;

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::WateringEvent;

    #[test]
    fn round_trip_merges_without_duplicates() {
        let source = Store::in_memory().unwrap();
        let mut p = Plant::new("Ficus");
        p.room = "Wohnzimmer".to_string();
        source.upsert_plant(&p).unwrap();
        source.add_event(&WateringEvent::new(p.id, 300)).unwrap();

        let json = export_bundle(&source).unwrap().to_json().unwrap();
        let target = Store::in_memory().unwrap();
        let report = import_bundle(&target, &BackupBundle::from_json(&json).unwrap()).unwrap();

        assert_eq!(report.plants_added, 1);
        assert_eq!(report.events_added, 1);
        assert_eq!(target.events(None, 10).unwrap().len(), 1);

        let second = import_bundle(&target, &BackupBundle::from_json(&json).unwrap()).unwrap();
        assert_eq!(second.events_duplicate, 1);
        assert_eq!(target.events(None, 10).unwrap().len(), 1);
    }

    #[test]
    fn special_care_tasks_and_events_survive_backup_round_trip() {
        let source = Store::in_memory().unwrap();
        let care = crate::catalog::find("monstera").unwrap();
        let mut p = Plant::new("Monstera");
        p.special_care_tasks = crate::catalog::default_special_care_tasks(care);
        p.fertilizer_snoozed_until = Some(chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
        source.upsert_plant(&p).unwrap();
        let task_id = p.special_care_tasks[0].id.clone();
        let event = source
            .complete_special_care(p.id, &task_id, "backup")
            .unwrap();

        let json = export_bundle(&source).unwrap().to_json().unwrap();
        let target = Store::in_memory().unwrap();
        let report = import_bundle(&target, &BackupBundle::from_json(&json).unwrap()).unwrap();
        assert_eq!(report.plants_added, 1);
        let imported = target.plant(p.id).unwrap().unwrap();
        assert_eq!(
            imported.special_care_tasks.len(),
            p.special_care_tasks.len()
        );
        assert_eq!(
            imported.special_care_tasks[0].kind,
            p.special_care_tasks[0].kind
        );
        assert_eq!(
            imported.fertilizer_snoozed_until,
            p.fertilizer_snoozed_until
        );
        let events = target.events(Some(p.id), 100).unwrap();
        assert!(events.iter().any(|item| {
            item.id == event.id && item.special_care_task_id.as_deref() == Some(task_id.as_str())
        }));

        // Re-importing is idempotent.
        let second = import_bundle(&target, &BackupBundle::from_json(&json).unwrap()).unwrap();
        assert_eq!(second.events_duplicate, 1);
    }

    #[test]
    fn rejects_newer_schema_and_wrong_format() {
        let store = Store::in_memory().unwrap();
        let mut bundle = export_bundle(&store).unwrap();
        bundle.schema_version += 1;
        assert!(matches!(
            bundle.validate(),
            Err(Error::UnsupportedBackup { .. })
        ));

        bundle.schema_version = BACKUP_SCHEMA_VERSION;
        bundle.format = "something/else".to_string();
        assert!(bundle.validate().is_err());
    }

    #[test]
    fn derived_and_device_local_differences_do_not_raise_conflicts() {
        let local_store = Store::in_memory().unwrap();
        let care = crate::catalog::find("monstera").unwrap();
        let mut local = Plant::new("Monstera");
        local.schedule.interval_days = 9;
        local.photo_path = Some("/local/photos/plant-1.jpg".to_string());
        local.diary_photos.push(crate::model::DiaryPhoto {
            id: "diary-1".to_string(),
            path: Some("/local/photos/diary-1.jpg".to_string()),
            added_at: local.updated_at,
        });
        local.special_care_tasks = crate::catalog::default_special_care_tasks(care);
        local_store.upsert_plant(&local).unwrap();
        let fixed_time = local.updated_at;

        // A pre-v5 remote has no special-care tasks, an older derived
        // interval and content-addressed photo names, all with the same
        // updated_at.
        let remote_store = Store::in_memory().unwrap();
        let mut remote = local.clone();
        remote.updated_at = fixed_time;
        remote.special_care_tasks.clear();
        remote.schedule.interval_days = 7;
        remote.photo_path = Some("water-me-photo-0123456789abcdef.jpg".to_string());
        remote.diary_photos[0].path = Some("water-me-photo-fedcba9876543210.jpg".to_string());
        remote_store.upsert_plant(&remote).unwrap();
        let mut bundle = export_bundle(&remote_store).unwrap();
        let first = import_bundle(&local_store, &bundle).unwrap();
        assert!(first.conflicts.is_empty());
        let kept = local_store.plant(local.id).unwrap().unwrap();
        assert_eq!(
            kept.special_care_tasks.len(),
            local.special_care_tasks.len()
        );
        assert_eq!(
            kept.photo_path.as_deref(),
            Some("/local/photos/plant-1.jpg")
        );
        assert_eq!(
            kept.diary_photos[0].path.as_deref(),
            Some("/local/photos/diary-1.jpg")
        );

        // Re-importing the same remote stays quiet.
        let second = import_bundle(&local_store, &bundle).unwrap();
        assert!(second.conflicts.is_empty());
        assert_eq!(second.plants_unchanged, 1);

        // A real content difference at the same timestamp is still reported.
        let mut conflicting = remote.clone();
        conflicting.name = "Anderer Name".to_string();
        bundle.plants = vec![conflicting];
        let third = import_bundle(&local_store, &bundle).unwrap();
        assert_eq!(third.conflicts.len(), 1);
        assert_eq!(
            local_store.plant(local.id).unwrap().unwrap().name,
            "Monstera"
        );
    }

    #[test]
    fn same_timestamp_import_adopts_downloaded_photo_paths() {
        let dir = std::env::temp_dir().join(format!("water-me-photo-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let profile_file = dir.join("cached-profile.jpg");
        let diary_file = dir.join("cached-diary.jpg");
        std::fs::write(&profile_file, b"profile-bytes").unwrap();
        std::fs::write(&diary_file, b"diary-bytes").unwrap();

        let local_store = Store::in_memory().unwrap();
        let mut local = Plant::new("Monstera");
        local.photo_path = Some("/dead/husband/plant.jpg".to_string());
        local.diary_photos.push(crate::model::DiaryPhoto {
            id: "diary-1".to_string(),
            path: Some("/dead/husband/diary.jpg".to_string()),
            added_at: local.updated_at,
        });
        local_store.upsert_plant(&local).unwrap();

        let remote_store = Store::in_memory().unwrap();
        let mut remote = local.clone();
        remote.photo_path = Some(profile_file.to_string_lossy().to_string());
        remote.diary_photos[0].path = Some(diary_file.to_string_lossy().to_string());
        remote_store.upsert_plant(&remote).unwrap();

        let bundle = export_bundle(&remote_store).unwrap();
        let report = import_bundle(&local_store, &bundle).unwrap();
        assert!(report.conflicts.is_empty());
        let merged = local_store.plant(local.id).unwrap().unwrap();
        assert_eq!(
            merged.photo_path.as_deref(),
            Some(profile_file.to_string_lossy().as_ref())
        );
        assert_eq!(
            merged.diary_photos[0].path.as_deref(),
            Some(diary_file.to_string_lossy().as_ref())
        );
        assert_eq!(merged.updated_at, local.updated_at);

        // A valid local photo path is never replaced by a missing incoming one.
        let mut missing_remote = remote.clone();
        missing_remote.photo_path = None;
        missing_remote.diary_photos[0].path = None;
        let other_store = Store::in_memory().unwrap();
        other_store.upsert_plant(&missing_remote).unwrap();
        let bundle = export_bundle(&other_store).unwrap();
        import_bundle(&local_store, &bundle).unwrap();
        let kept = local_store.plant(local.id).unwrap().unwrap();
        assert_eq!(
            kept.photo_path.as_deref(),
            Some(profile_file.to_string_lossy().as_ref())
        );
        assert_eq!(
            kept.diary_photos[0].path.as_deref(),
            Some(diary_file.to_string_lossy().as_ref())
        );
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn legacy_backup_without_diary_photos_keeps_the_single_photo() {
        let source = Store::in_memory().unwrap();
        let mut plant = Plant::new("Legacy");
        plant.photo_path = Some("/photos/old.jpg".to_string());
        source.upsert_plant(&plant).unwrap();
        let bundle = export_bundle(&source).unwrap();
        let mut value = serde_json::to_value(&bundle).unwrap();
        value["plants"][0]
            .as_object_mut()
            .unwrap()
            .remove("diary_photos");
        for field in [
            "pot_size_cm",
            "pot_height_cm",
            "pot_material",
            "drainage",
            "substrate",
        ] {
            value["plants"][0].as_object_mut().unwrap().remove(field);
        }
        let legacy = BackupBundle::from_json(&value.to_string()).unwrap();

        let target = Store::in_memory().unwrap();
        let report = import_bundle(&target, &legacy).unwrap();
        assert!(report.conflicts.is_empty());
        let imported = target.plant(plant.id).unwrap().unwrap();
        assert_eq!(imported.photo_path.as_deref(), Some("/photos/old.jpg"));
        assert!(imported.diary_photos.is_empty());
        assert!(imported.pot_size_cm.is_none());
        assert!(imported.pot_height_cm.is_none());
        assert!(imported.pot_material.is_none());
        assert!(imported.drainage.is_none());
        assert!(imported.substrate.is_none());
    }
}
