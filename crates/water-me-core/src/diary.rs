//! Plant diary view: care events written from the plant's perspective plus
//! the photo gallery (#15).
//!
//! Only text is localized here; numbers (watering amount, dates, limits) stay
//! language-independent. The six full languages carry their own text,
//! UI-only languages fall back to English like the rest of the catalogue.

use crate::catalog::{self, Language};
use crate::model::{DiaryPhoto, Plant, SpecialCareKind, WateringEvent, FERTILIZE_TASK_ID};
use chrono::{DateTime, Utc};
use serde::Serialize;

/// Maximum number of visible photos per plant (profile photo included).
pub const MAX_DIARY_PHOTOS: usize = 10;
/// Only the most recent waterings are shown in the diary.
pub const MAX_WATERING_ENTRIES: usize = 5;
/// Stable pseudo id for the profile photo in FFI operations.
pub const PROFILE_PHOTO_ID: &str = "profile";

#[derive(Debug, Clone, Serialize)]
pub struct DiaryPhotoView {
    pub id: String,
    pub path: Option<String>,
    pub added_at: DateTime<Utc>,
    pub is_profile: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiaryEntry {
    pub id: String,
    /// `watering`, `special_care` or `photo`.
    pub kind: &'static str,
    pub occurred_at: DateTime<Utc>,
    pub task_kind: Option<&'static str>,
    pub task_name: Option<String>,
    pub notes: String,
    /// Localized sentence written in the plant's voice.
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiaryView {
    pub plant_id: String,
    pub name: String,
    pub enabled: bool,
    pub photo_limit: usize,
    pub can_add_photo: bool,
    pub photos: Vec<DiaryPhotoView>,
    pub entries: Vec<DiaryEntry>,
}

fn normalized(language: Language) -> Language {
    match language {
        Language::UiOnly(_) => Language::En,
        other => other,
    }
}

fn watering_text(amount_ml: u32, language: Language) -> String {
    match normalized(language) {
        Language::De => {
            if amount_ml > 0 {
                format!("Ich habe {amount_ml} ml Wasser bekommen und fühle mich erfrischt.")
            } else {
                "Ich wurde gegossen und fühle mich erfrischt.".to_string()
            }
        }
        Language::En => {
            if amount_ml > 0 {
                format!("I got {amount_ml} ml of water and feel refreshed.")
            } else {
                "I was watered and feel refreshed.".to_string()
            }
        }
        Language::Fr => {
            if amount_ml > 0 {
                format!("J'ai reçu {amount_ml} ml d'eau et je me sens rafraîchi.")
            } else {
                "On m'a arrosé et je me sens rafraîchi.".to_string()
            }
        }
        Language::Es => {
            if amount_ml > 0 {
                format!("Recibí {amount_ml} ml de agua y me siento mejor.")
            } else {
                "Me regaron y me siento mejor.".to_string()
            }
        }
        Language::Zh => {
            if amount_ml > 0 {
                format!("我喝了 {amount_ml} 毫升水，感觉清爽多了。")
            } else {
                "我被浇了水，感觉清爽多了。".to_string()
            }
        }
        Language::Tl => {
            if amount_ml > 0 {
                format!(
                    "Nakatanggap ako ng {amount_ml} ml na tubig at pakiramdam ko ay sariwa ako."
                )
            } else {
                "Diniligan ako at pakiramdam ko ay sariwa ako.".to_string()
            }
        }
        Language::UiOnly(_) => unreachable!("normalized to English"),
    }
}

fn care_text(kind: SpecialCareKind, task_name: &str, language: Language) -> String {
    match normalized(language) {
        Language::De => match kind {
            SpecialCareKind::Fertilize => {
                "Ich habe Dünger bekommen und wachse jetzt kräftig weiter.".to_string()
            }
            SpecialCareKind::LeafCleaning => {
                "Meine Blätter wurden abgewischt – jetzt glänze ich wieder.".to_string()
            }
            SpecialCareKind::Misting => {
                "Ich wurde fein besprüht und fühle mich erfrischt.".to_string()
            }
            SpecialCareKind::Rotating => {
                "Ich wurde gedreht, damit ich von allen Seiten gleichmäßig Licht bekomme."
                    .to_string()
            }
            SpecialCareKind::Pruning => {
                "Ich wurde zurückgeschnitten und kann jetzt frisch austreiben.".to_string()
            }
            SpecialCareKind::PestControl => {
                "Meine Blätter wurden auf Schädlinge kontrolliert – alles in Ordnung.".to_string()
            }
            SpecialCareKind::Repotting => {
                "Ich habe frische Erde und ein neues Zuhause bekommen.".to_string()
            }
            SpecialCareKind::Custom => {
                if task_name.trim().is_empty() {
                    "Eine eigene Pflegeaufgabe wurde für mich erledigt.".to_string()
                } else {
                    format!(
                        "Die Aufgabe „{}“ wurde für mich erledigt.",
                        task_name.trim()
                    )
                }
            }
        },
        Language::En => match kind {
            SpecialCareKind::Fertilize => {
                "I got some fertilizer and am growing strong now.".to_string()
            }
            SpecialCareKind::LeafCleaning => {
                "My leaves were wiped clean – I am shining again.".to_string()
            }
            SpecialCareKind::Misting => "I was gently misted and feel refreshed.".to_string(),
            SpecialCareKind::Rotating => {
                "I was turned so I get even light from all sides.".to_string()
            }
            SpecialCareKind::Pruning => "I was pruned and can sprout fresh growth now.".to_string(),
            SpecialCareKind::PestControl => {
                "My leaves were checked for pests – all clear.".to_string()
            }
            SpecialCareKind::Repotting => "I got fresh soil and a new home.".to_string(),
            SpecialCareKind::Custom => {
                if task_name.trim().is_empty() {
                    "A custom care task was done for me.".to_string()
                } else {
                    format!("The task “{}” was done for me.", task_name.trim())
                }
            }
        },
        Language::Fr => match kind {
            SpecialCareKind::Fertilize => {
                "J'ai reçu de l'engrais et je pousse maintenant vigoureusement.".to_string()
            }
            SpecialCareKind::LeafCleaning => {
                "Mes feuilles ont été essuyées – je brille à nouveau.".to_string()
            }
            SpecialCareKind::Misting => {
                "On m'a brumisé délicatement et je me sens rafraîchi.".to_string()
            }
            SpecialCareKind::Rotating => {
                "On m'a tourné pour que je reçoive une lumière uniforme de tous les côtés."
                    .to_string()
            }
            SpecialCareKind::Pruning => {
                "J'ai été taillé et je peux maintenant produire de nouvelles pousses.".to_string()
            }
            SpecialCareKind::PestControl => {
                "Mes feuilles ont été contrôlées à la recherche de parasites – tout va bien."
                    .to_string()
            }
            SpecialCareKind::Repotting => {
                "J'ai reçu de la terre fraîche et un nouveau chez-moi.".to_string()
            }
            SpecialCareKind::Custom => {
                if task_name.trim().is_empty() {
                    "Une tâche d'entretien personnalisée a été effectuée pour moi.".to_string()
                } else {
                    format!(
                        "La tâche « {} » a été effectuée pour moi.",
                        task_name.trim()
                    )
                }
            }
        },
        Language::Es => match kind {
            SpecialCareKind::Fertilize => "Recibí abono y ahora crezco con fuerza.".to_string(),
            SpecialCareKind::LeafCleaning => "Limpiaron mis hojas – vuelvo a brillar.".to_string(),
            SpecialCareKind::Misting => {
                "Me pulverizaron con cuidado y me siento fresca.".to_string()
            }
            SpecialCareKind::Rotating => {
                "Me giraron para recibir luz uniforme por todos los lados.".to_string()
            }
            SpecialCareKind::Pruning => "Me podaron y ahora puedo brotar de nuevo.".to_string(),
            SpecialCareKind::PestControl => {
                "Revisaron mis hojas en busca de plagas – todo en orden.".to_string()
            }
            SpecialCareKind::Repotting => "Recibí tierra fresca y un nuevo hogar.".to_string(),
            SpecialCareKind::Custom => {
                if task_name.trim().is_empty() {
                    "Se realizó una tarea de cuidado personalizada por mí.".to_string()
                } else {
                    format!("La tarea «{}» se realizó por mí.", task_name.trim())
                }
            }
        },
        Language::Zh => match kind {
            SpecialCareKind::Fertilize => "我得到了肥料，现在长得更壮了。".to_string(),
            SpecialCareKind::LeafCleaning => "我的叶子被擦干净了——我又亮起来了。".to_string(),
            SpecialCareKind::Misting => "我被细细地喷了水，感觉很清爽。".to_string(),
            SpecialCareKind::Rotating => "我被转了个方向，这样四面都能均匀照到光。".to_string(),
            SpecialCareKind::Pruning => "我被修剪了，现在可以长出新芽了。".to_string(),
            SpecialCareKind::PestControl => "我的叶子检查过害虫了——一切正常。".to_string(),
            SpecialCareKind::Repotting => "我换上了新土，也有了新家。".to_string(),
            SpecialCareKind::Custom => {
                if task_name.trim().is_empty() {
                    "有一项自定义护理任务已经为我完成。".to_string()
                } else {
                    format!("“{}”这项任务已经为我完成。", task_name.trim())
                }
            }
        },
        Language::Tl => match kind {
            SpecialCareKind::Fertilize => {
                "Nabigyan ako ng pataba at malakas na akong tumutubo ngayon.".to_string()
            }
            SpecialCareKind::LeafCleaning => {
                "Pinunasan ang mga dahon ko – kumikislap na ako muli.".to_string()
            }
            SpecialCareKind::Misting => {
                "Banayad akong binisikahan ng tubig at pakiramdam ko ay sariwa ako.".to_string()
            }
            SpecialCareKind::Rotating => {
                "Inikot ako para pantay ang liwanag na natatanggap ko sa lahat ng panig."
                    .to_string()
            }
            SpecialCareKind::Pruning => {
                "Pinungusan ako at makakapaglabas na ako ng bagong usbong.".to_string()
            }
            SpecialCareKind::PestControl => {
                "Sinuri ang mga dahon ko para sa peste – maayos ang lahat.".to_string()
            }
            SpecialCareKind::Repotting => {
                "Nabigyan ako ng sariwang lupa at bagong tahanan.".to_string()
            }
            SpecialCareKind::Custom => {
                if task_name.trim().is_empty() {
                    "May natapos na pasadyang gawain sa pag-aalaga para sa akin.".to_string()
                } else {
                    format!("Natapos para sa akin ang gawing “{}”.", task_name.trim())
                }
            }
        },
        Language::UiOnly(_) => unreachable!("normalized to English"),
    }
}

fn photo_text(language: Language) -> String {
    match normalized(language) {
        Language::De => "Ein neues Foto von mir wurde ins Tagebuch geklebt.".to_string(),
        Language::En => "A new photo of me was added to the diary.".to_string(),
        Language::Fr => "Une nouvelle photo de moi a été ajoutée au journal.".to_string(),
        Language::Es => "Se añadió una nueva foto mía al diario.".to_string(),
        Language::Zh => "日记里贴上了一张我的新照片。".to_string(),
        Language::Tl => "May bagong larawan ko na idinagdag sa talaarawan.".to_string(),
        Language::UiOnly(_) => unreachable!("normalized to English"),
    }
}

fn special_care_kind_of(event: &WateringEvent) -> SpecialCareKind {
    if event.fertilized {
        return SpecialCareKind::Fertilize;
    }
    if let Some(kind) = event.special_care_kind {
        return kind;
    }
    if event.special_care_task_id.as_deref() == Some(FERTILIZE_TASK_ID) {
        return SpecialCareKind::Fertilize;
    }
    SpecialCareKind::Custom
}

fn task_name_for(
    plant: &Plant,
    event: &WateringEvent,
    kind: SpecialCareKind,
    language: Language,
) -> String {
    let custom = event
        .special_care_task_id
        .as_deref()
        .and_then(|id| plant.special_care_tasks.iter().find(|task| task.id == id))
        .map(|task| task.name.trim().to_string())
        .unwrap_or_default();
    if kind == SpecialCareKind::Custom && !custom.is_empty() {
        custom
    } else {
        catalog::special_care_kind_title(kind, language).to_string()
    }
}

/// Visible photo list: the profile photo comes first (if set), followed by
/// diary photos in chronological order. A diary photo that is currently also
/// the profile photo is not shown twice.
pub fn photos_for(plant: &Plant) -> Vec<DiaryPhotoView> {
    let mut photos = Vec::new();
    let profile = plant
        .photo_path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty());
    if let Some(path) = profile {
        photos.push(DiaryPhotoView {
            id: PROFILE_PHOTO_ID.to_string(),
            path: Some(path.to_string()),
            added_at: plant.created_at,
            is_profile: true,
        });
    }
    let mut diary: Vec<&DiaryPhoto> = plant.diary_photos.iter().collect();
    diary.sort_by(|a, b| a.added_at.cmp(&b.added_at).then_with(|| a.id.cmp(&b.id)));
    for photo in diary {
        let path = photo
            .path
            .as_deref()
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(str::to_string);
        if path.is_some() && profile == path.as_deref() {
            continue;
        }
        photos.push(DiaryPhotoView {
            id: photo.id.clone(),
            path,
            added_at: photo.added_at,
            is_profile: false,
        });
    }
    photos
}

/// Whether an event is only a synthetic cycle baseline (auto-seeded when
/// adding a plant or by the schema-v5 migration) rather than a care action the
/// user actually performed. New seeds carry the `seeded` flag; the fallbacks
/// also recognize seeds stored by older builds before the flag existed.
fn is_seeded_baseline(plant: &Plant, event: &WateringEvent) -> bool {
    if event.seeded {
        return true;
    }
    // Deterministic ids of the schema-v5 migration seeds.
    if let Some(task_id) = event.special_care_task_id.as_deref() {
        let seed_id =
            crate::store::stable_uuid(&["special-care-seed", &plant.id.to_string(), task_id]);
        if event.id == seed_id {
            return true;
        }
    }
    // Old `plant_add` seeds were written right after the plant row (within
    // milliseconds) with no note. Real care actions happen later.
    let created_delta = (event.created_at - plant.created_at).num_milliseconds();
    if !(0..=2_000).contains(&created_delta) || !event.notes.trim().is_empty() {
        return false;
    }
    if event.fertilized || event.is_watering() {
        // Synthetic watering/fertilizing baselines start their cycle "now"
        // at plant creation time (just before/at `created_at`). An explicitly
        // entered past date from the add dialog is real history and stays.
        let occurred_delta = (event.occurred_at - plant.created_at).num_milliseconds();
        return (-2_000..=0).contains(&occurred_delta);
    }
    // Special-care catalogue seeds are always synthetic: the add dialog has
    // no explicit "last done" date for those tasks, so they are dated at
    // plant creation time or at the given initial watering date, never later.
    // Real completions always occur after the plant was created.
    (event.special_care_task_id.is_some() || event.special_care_kind.is_some())
        && event.occurred_at <= plant.created_at
}

/// Diary timeline: all special-care completions, the last five real waterings
/// and photo additions, newest first. Synthetic baseline seeds are excluded.
pub fn entries_for(
    plant: &Plant,
    special_care_events: &[WateringEvent],
    watering_events: &[WateringEvent],
    language: Language,
    enabled: bool,
) -> Vec<DiaryEntry> {
    let mut entries = Vec::new();
    for event in special_care_events {
        if is_seeded_baseline(plant, event) {
            continue;
        }
        let kind = special_care_kind_of(event);
        let task_name = task_name_for(plant, event, kind, language);
        entries.push(DiaryEntry {
            id: event.id.to_string(),
            kind: "special_care",
            occurred_at: event.occurred_at,
            task_kind: Some(kind.as_str()),
            task_name: Some(task_name.clone()),
            notes: event.notes.clone(),
            text: care_text(kind, &task_name, language),
        });
    }
    for event in watering_events
        .iter()
        .filter(|event| !is_seeded_baseline(plant, event))
        .take(MAX_WATERING_ENTRIES)
    {
        entries.push(DiaryEntry {
            id: event.id.to_string(),
            kind: "watering",
            occurred_at: event.occurred_at,
            task_kind: None,
            task_name: None,
            notes: event.notes.clone(),
            text: watering_text(event.amount_ml, language),
        });
    }
    for photo in &plant.diary_photos {
        if photo
            .path
            .as_deref()
            .map(str::trim)
            .is_some_and(|path| !path.is_empty())
        {
            entries.push(DiaryEntry {
                id: photo.id.clone(),
                kind: "photo",
                occurred_at: photo.added_at,
                task_kind: None,
                task_name: None,
                notes: String::new(),
                text: photo_text(language),
            });
        }
    }
    entries.sort_by(|a, b| {
        b.occurred_at
            .cmp(&a.occurred_at)
            .then_with(|| a.id.cmp(&b.id))
    });
    // Keep `enabled` out of the sorting logic; the caller decides whether the
    // diary is shown, but the view still reports the current setting.
    let _ = enabled;
    entries
}

pub fn view(
    plant: &Plant,
    special_care_events: &[WateringEvent],
    watering_events: &[WateringEvent],
    language: Language,
    enabled: bool,
) -> DiaryView {
    let photos = photos_for(plant);
    DiaryView {
        plant_id: plant.id.to_string(),
        name: plant.name.clone(),
        enabled,
        photo_limit: MAX_DIARY_PHOTOS,
        can_add_photo: photos.len() < MAX_DIARY_PHOTOS,
        entries: entries_for(
            plant,
            special_care_events,
            watering_events,
            language,
            enabled,
        ),
        photos,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SpecialCareTask;

    const FULL_LANGUAGES: [Language; 6] = [
        Language::De,
        Language::En,
        Language::Fr,
        Language::Es,
        Language::Zh,
        Language::Tl,
    ];

    #[test]
    fn watering_text_exists_in_all_full_languages() {
        for language in FULL_LANGUAGES {
            let with_amount = watering_text(300, language);
            let without_amount = watering_text(0, language);
            assert!(!with_amount.trim().is_empty(), "{language:?}");
            assert!(!without_amount.trim().is_empty(), "{language:?}");
            assert_ne!(with_amount, without_amount, "{language:?}");
        }
        assert!(watering_text(300, Language::De).contains("300"));
        assert!(watering_text(300, Language::UiOnly("it")).contains("300"));
    }

    #[test]
    fn care_text_exists_for_every_kind_and_language() {
        let kinds = [
            SpecialCareKind::Fertilize,
            SpecialCareKind::LeafCleaning,
            SpecialCareKind::Misting,
            SpecialCareKind::Rotating,
            SpecialCareKind::Pruning,
            SpecialCareKind::PestControl,
            SpecialCareKind::Repotting,
            SpecialCareKind::Custom,
        ];
        for language in FULL_LANGUAGES {
            assert!(!photo_text(language).trim().is_empty(), "{language:?}");
            for kind in kinds {
                let plain = care_text(kind, "", language);
                assert!(!plain.trim().is_empty(), "{language:?}/{kind:?}");
                let custom = care_text(kind, "Wurzeln gießen", language);
                assert!(!custom.trim().is_empty(), "{language:?}/{kind:?}");
            }
        }
    }

    #[test]
    fn photos_put_profile_first_and_hide_duplicate_entries() {
        let mut plant = Plant::new("Ficus");
        plant.photo_path = Some("/photos/profile.jpg".to_string());
        plant.diary_photos.push(DiaryPhoto {
            id: "same".to_string(),
            path: Some("/photos/profile.jpg".to_string()),
            added_at: Utc::now(),
        });
        plant.diary_photos.push(DiaryPhoto {
            id: "newer".to_string(),
            path: Some("/photos/new.jpg".to_string()),
            added_at: Utc::now(),
        });
        let photos = photos_for(&plant);
        assert_eq!(photos.len(), 2);
        assert_eq!(photos[0].id, PROFILE_PHOTO_ID);
        assert!(photos[0].is_profile);
        assert_eq!(photos[1].id, "newer");
        assert!(!photos[1].is_profile);
    }

    #[test]
    fn timeline_contains_special_care_and_only_five_waterings() {
        let mut plant = Plant::new("Monstera");
        plant.special_care_tasks.push(SpecialCareTask::new(
            "custom-1",
            SpecialCareKind::Custom,
            14,
            Vec::new(),
        ));
        plant.special_care_tasks[0].name = "Blätter drehen".to_string();

        let mut care = WateringEvent::new(plant.id, 0);
        care.special_care_task_id = Some("custom-1".to_string());
        care.special_care_kind = Some(SpecialCareKind::Custom);
        care.occurred_at = plant.created_at + chrono::Duration::hours(2);
        care.created_at = care.occurred_at;
        let mut fertilize = WateringEvent::new(plant.id, 0);
        fertilize.fertilized = true;
        fertilize.occurred_at = plant.created_at + chrono::Duration::hours(3);
        fertilize.created_at = fertilize.occurred_at;

        let waterings: Vec<WateringEvent> = (0..7)
            .map(|index| {
                let mut event = WateringEvent::new(plant.id, 200 + index);
                event.occurred_at = plant.created_at - chrono::Duration::days(i64::from(6 - index));
                event.created_at = event.occurred_at + chrono::Duration::hours(1);
                event
            })
            .collect();

        let entries = entries_for(&plant, &[care, fertilize], &waterings, Language::De, true);
        let special: Vec<_> = entries
            .iter()
            .filter(|entry| entry.kind == "special_care")
            .collect();
        let watering: Vec<_> = entries
            .iter()
            .filter(|entry| entry.kind == "watering")
            .collect();
        assert_eq!(special.len(), 2);
        assert_eq!(watering.len(), MAX_WATERING_ENTRIES);
        assert!(entries
            .windows(2)
            .all(|pair| pair[0].occurred_at >= pair[1].occurred_at));
        assert!(special
            .iter()
            .any(|entry| entry.task_name.as_deref() == Some("Blätter drehen")));
        assert!(special.iter().any(|entry| entry.text.contains("Dünger")));
    }

    #[test]
    fn synthetic_seed_events_are_excluded_from_the_diary() {
        let now = Utc::now();
        let mut plant = Plant::new("Ficus");
        plant.created_at = now;
        plant.special_care_tasks.push(SpecialCareTask::new(
            "default:misting",
            SpecialCareKind::Misting,
            7,
            Vec::new(),
        ));
        let task_id = plant.special_care_tasks[0].id.clone();

        // Old plant_add seeds without the `seeded` flag: created right after
        // the plant, no note, occurred at plant creation time.
        let mut seed_watering = WateringEvent::new(plant.id, 300);
        seed_watering.occurred_at = now - chrono::Duration::milliseconds(1);
        seed_watering.created_at = now + chrono::Duration::milliseconds(5);
        let mut seed_care = WateringEvent::new(plant.id, 0);
        seed_care.special_care_task_id = Some(task_id.clone());
        seed_care.special_care_kind = Some(SpecialCareKind::Misting);
        seed_care.occurred_at = now - chrono::Duration::milliseconds(1);
        seed_care.created_at = now + chrono::Duration::milliseconds(5);
        let mut seed_fertilize = WateringEvent::new(plant.id, 0);
        seed_fertilize.fertilized = true;
        seed_fertilize.occurred_at = now - chrono::Duration::milliseconds(1);
        seed_fertilize.created_at = now + chrono::Duration::milliseconds(5);

        // Schema-v5 migration seed with its deterministic id and a later time.
        let mut legacy_migration = WateringEvent::new(plant.id, 0);
        legacy_migration.id =
            crate::store::stable_uuid(&["special-care-seed", &plant.id.to_string(), &task_id]);
        legacy_migration.special_care_task_id = Some(task_id.clone());
        legacy_migration.special_care_kind = Some(SpecialCareKind::Misting);
        legacy_migration.occurred_at = now + chrono::Duration::days(1);
        legacy_migration.created_at = legacy_migration.occurred_at;

        // Explicit "last watered" date from the add dialog (past date) is real.
        let mut explicit_watering = WateringEvent::new(plant.id, 300);
        explicit_watering.occurred_at = now - chrono::Duration::days(3);
        explicit_watering.created_at = now + chrono::Duration::milliseconds(4);

        // A real action later is visible.
        let mut real_watering = WateringEvent::new(plant.id, 300);
        real_watering.occurred_at = now + chrono::Duration::hours(4);
        real_watering.created_at = real_watering.occurred_at;

        let seed_watering_id = seed_watering.id.to_string();
        let seed_care_id = seed_care.id.to_string();
        let seed_fertilize_id = seed_fertilize.id.to_string();
        let legacy_migration_id = legacy_migration.id.to_string();
        let explicit_watering_id = explicit_watering.id.to_string();
        let real_watering_id = real_watering.id.to_string();
        let entries = entries_for(
            &plant,
            &[seed_care, legacy_migration, seed_fertilize],
            &[seed_watering, explicit_watering, real_watering],
            Language::De,
            true,
        );
        assert_eq!(entries.len(), 2, "entries: {entries:?}");
        assert!(entries.iter().all(|entry| entry.kind == "watering"));
        assert!(entries.iter().any(|entry| entry.id == real_watering_id));
        assert!(entries.iter().any(|entry| entry.id == explicit_watering_id));
        assert!(!entries.iter().any(|entry| entry.id == seed_watering_id));
        assert!(!entries.iter().any(|entry| entry.id == seed_care_id));
        assert!(!entries.iter().any(|entry| entry.id == seed_fertilize_id));
        assert!(!entries.iter().any(|entry| entry.id == legacy_migration_id));
    }
}
