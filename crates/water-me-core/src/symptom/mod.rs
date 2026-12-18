//! Offline symptom guide for common houseplant problems (#14).
//!
//! The guide is a curated, fully offline reference: it never diagnoses and
//! carries an explicit disclaimer. All entries have the same stable ids in
//! every language; only the text is localized. The six full languages carry
//! their own translation, UI-only languages fall back to English.
//!
//! Sources and the editorial rationale live in `docs/PLANT_CARE_RESEARCH.md`.
//! Never add numeric care values here without a source; the guide is
//! qualitative on purpose.

use crate::catalog::Language;
use serde::Serialize;

mod de;
mod en;
mod es;
mod fr;
mod tl;
mod zh;

/// Stable ids in display order. Every language module provides one [`Text`]
/// per id in the same order.
pub const IDS: [&str; 16] = [
    "yellow_leaves",
    "brown_leaf_tips",
    "wilting",
    "root_rot",
    "spider_mites",
    "fungus_gnats",
    "mealybugs",
    "scale_insects",
    "thrips",
    "aphids",
    "sunburn",
    "overfertilization",
    "nutrient_deficiency",
    "leggy_growth",
    "leaf_drop",
    "bud_drop",
];

pub struct Text {
    pub title: &'static str,
    pub signs: &'static [&'static str],
    pub causes: &'static [&'static str],
    pub actions: &'static [&'static str],
    pub prevention: &'static [&'static str],
}

#[derive(Debug, Clone, Serialize)]
pub struct SymptomEntry {
    pub id: &'static str,
    pub title: &'static str,
    /// Recognition features ("woran erkenne ich es").
    pub signs: &'static [&'static str],
    /// Likely causes.
    pub causes: &'static [&'static str],
    /// Immediate measures.
    pub actions: &'static [&'static str],
    /// Prevention.
    pub prevention: &'static [&'static str],
}

#[derive(Debug, Clone, Serialize)]
pub struct SymptomGuide {
    /// Short note that this is guidance, not a remote diagnosis.
    pub disclaimer: &'static str,
    pub entries: Vec<SymptomEntry>,
}

fn table(language: Language) -> (&'static str, &'static [Text]) {
    match language {
        Language::De => (de::DISCLAIMER, de::TEXTS),
        Language::En => (en::DISCLAIMER, en::TEXTS),
        Language::Fr => (fr::DISCLAIMER, fr::TEXTS),
        Language::Es => (es::DISCLAIMER, es::TEXTS),
        Language::Zh => (zh::DISCLAIMER, zh::TEXTS),
        Language::Tl => (tl::DISCLAIMER, tl::TEXTS),
        Language::UiOnly(_) => (en::DISCLAIMER, en::TEXTS),
    }
}

/// Complete localized symptom guide for the given UI/catalogue language.
pub fn guide(language: Language) -> SymptomGuide {
    let (disclaimer, texts) = table(language);
    debug_assert_eq!(IDS.len(), texts.len());
    let entries = IDS
        .iter()
        .zip(texts.iter())
        .map(|(id, text)| SymptomEntry {
            id,
            title: text.title,
            signs: text.signs,
            causes: text.causes,
            actions: text.actions,
            prevention: text.prevention,
        })
        .collect();
    SymptomGuide {
        disclaimer,
        entries,
    }
}

/// Disclaimer only, for callers that just need the short caveat.
pub fn disclaimer(language: Language) -> &'static str {
    table(language).0
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_LANGUAGES: [Language; 6] = [
        Language::De,
        Language::En,
        Language::Fr,
        Language::Es,
        Language::Zh,
        Language::Tl,
    ];

    #[test]
    fn guide_has_at_least_fourteen_complete_entries_in_all_full_languages() {
        let mut ids = std::collections::HashSet::new();
        for id in IDS {
            assert!(ids.insert(id), "duplicate symptom id {id}");
        }
        assert!(IDS.len() >= 14 && IDS.len() <= 20, "{} entries", IDS.len());

        for language in FULL_LANGUAGES {
            let guide = guide(language);
            assert!(!guide.disclaimer.trim().is_empty(), "{language:?}");
            assert_eq!(guide.entries.len(), IDS.len(), "{language:?}");
            for entry in &guide.entries {
                let place = format!("{language:?}/{}", entry.id);
                assert!(!entry.title.trim().is_empty(), "{place}");
                for (name, bullets) in [
                    ("signs", entry.signs),
                    ("causes", entry.causes),
                    ("actions", entry.actions),
                    ("prevention", entry.prevention),
                ] {
                    assert!(
                        !bullets.is_empty(),
                        "{place}: section {name} must not be empty"
                    );
                    for bullet in bullets {
                        assert!(!bullet.trim().is_empty(), "{place}/{name}: empty bullet");
                    }
                }
            }
        }
    }

    #[test]
    fn all_full_languages_are_actually_translated() {
        let german = guide(Language::De);
        let english = guide(Language::En);
        let french = guide(Language::Fr);
        let spanish = guide(Language::Es);
        let chinese = guide(Language::Zh);
        let tagalog = guide(Language::Tl);
        for (index, entry) in english.entries.iter().enumerate() {
            assert_ne!(german.entries[index].title, entry.title);
            assert_ne!(french.entries[index].title, entry.title);
            assert_ne!(spanish.entries[index].title, entry.title);
            assert_ne!(chinese.entries[index].title, entry.title);
            assert_ne!(tagalog.entries[index].title, entry.title);
        }
    }

    #[test]
    fn ui_only_languages_fall_back_to_english() {
        let english = guide(Language::En);
        let italian = guide(Language::UiOnly("it"));
        assert_eq!(english.disclaimer, italian.disclaimer);
        assert_eq!(english.entries.len(), italian.entries.len());
        for (en, it) in english.entries.iter().zip(italian.entries.iter()) {
            assert_eq!(en.id, it.id);
            assert_eq!(en.title, it.title);
            assert_eq!(en.signs, it.signs);
            assert_eq!(en.actions, it.actions);
        }
    }
}
