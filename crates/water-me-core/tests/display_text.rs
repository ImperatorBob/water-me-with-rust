//! Guards against ASCII transliterations ("ae" instead of "ä") in *display*
//! text.
//!
//! Code, identifiers and catalogue keys stay ASCII on purpose (see
//! `AGENTS.md`). This only checks what a user actually sees: the German
//! catalogue and the Android string resources. The extendable list of known
//! transliterations lives in `fixtures/german-transliterations.txt`.

use std::path::{Path, PathBuf};
use water_me_core::catalog::{self, Language};

const TRANSLITERATIONS: &str = include_str!("fixtures/german-transliterations.txt");

fn banned() -> impl Iterator<Item = &'static str> {
    TRANSLITERATIONS
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
}

fn is_umlaut(c: char) -> bool {
    matches!(c, 'ä' | 'ö' | 'ü' | 'Ä' | 'Ö' | 'Ü' | 'ß')
}

fn res_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mobile/android/app/src/main/res")
}

fn read(dir: &str) -> String {
    std::fs::read_to_string(res_dir().join(dir).join("strings.xml"))
        .unwrap_or_else(|e| panic!("missing {dir}/strings.xml: {e}"))
}

fn assert_no_transliterations(place: &str, text: &str) {
    for token in banned() {
        assert!(
            !text.contains(token),
            "{place}: ASCII-Umschreibung '{token}' im Anzeigetext"
        );
    }
}

#[test]
fn german_catalogue_uses_proper_umlauts() {
    let mut entries_with_umlaut = 0usize;
    for care in catalog::CATALOG {
        let text = catalog::localized(care, Language::De);
        let mut fields = vec![text.display_name, text.care_notes, text.health_signs];
        fields.extend(text.aliases.iter().copied());
        for field in &fields {
            assert_no_transliterations(&format!("catalog/{}", care.key), field);
        }
        if fields.iter().any(|f| f.chars().any(is_umlaut)) {
            entries_with_umlaut += 1;
        }
    }
    assert!(
        entries_with_umlaut >= 80,
        "nur {entries_with_umlaut}/101 Einträge enthalten Umlaute/ß — \
         wurde der Katalog wieder ASCII-transliteriert?"
    );
}

#[test]
fn german_special_care_texts_use_proper_umlauts() {
    use water_me_core::SpecialCareKind;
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
    for kind in kinds {
        let title = catalog::special_care_kind_title(kind, Language::De);
        let instructions = catalog::special_care_instructions(kind, Language::De);
        assert_no_transliterations(
            &format!("catalog/special/{title}"),
            &format!("{title} {instructions}"),
        );
    }
}

#[test]
fn german_symptom_guide_uses_proper_umlauts() {
    for entry in water_me_core::symptom::guide(Language::De).entries {
        let mut text = entry.title.to_string();
        for bullet in entry
            .signs
            .iter()
            .chain(entry.causes)
            .chain(entry.actions)
            .chain(entry.prevention)
        {
            text.push(' ');
            text.push_str(bullet);
        }
        assert_no_transliterations(&format!("symptom/{}", entry.id), &text);
    }
    let disclaimer = water_me_core::symptom::disclaimer(Language::De);
    assert_no_transliterations("symptom/disclaimer", disclaimer);
}

#[test]
fn german_android_strings_use_proper_umlauts() {
    let xml = read("values");
    assert_no_transliterations("values/strings.xml", &xml);
    assert!(
        xml.chars().any(is_umlaut),
        "values/strings.xml enthält keine Umlaute/ß"
    );
}

/// Scripts with diacritics / non-Latin letters must not be silently
/// ASCII-transliterated either. ASCII-only languages (en, nl, id, tl/fil)
/// are intentionally not in this list.
#[test]
fn translations_keep_their_diacritics() {
    const NON_ASCII_LANGUAGES: &[&str] = &[
        "values-fr",
        "values-es",
        "values-pt",
        "values-pt-rBR",
        "values-it",
        "values-sv",
        "values-pl",
        "values-cs",
        "values-tr",
        "values-vi",
        "values-ru",
        "values-uk",
        "values-ja",
        "values-ko",
        "values-zh",
        "values-ar",
        "values-hi",
    ];
    for dir in NON_ASCII_LANGUAGES {
        let xml = read(dir);
        assert!(
            xml.chars().any(|c| c.is_alphabetic() && !c.is_ascii()),
            "{dir}/strings.xml hat seine Sonderzeichen verloren"
        );
    }
}

/// A room with air conditioning keeps a roughly constant temperature: the
/// heat term disappears and only the light-driven seasonal profile remains.
#[test]
fn air_conditioning_removes_the_heat_term() {
    let care = catalog::find("monstera").unwrap();
    let normal = catalog::Climate::new("DE", 7);
    let cooled = catalog::Climate::with_air_conditioning("DE", 7, true);
    assert!(normal.heat_factor() < 1.0);
    assert_eq!(cooled.heat_factor(), 1.0);
    assert!(cooled.effective_interval(care) > normal.effective_interval(care));
    // The seasonal (light) profile is still applied.
    let winter = catalog::Climate::with_air_conditioning("DE", 1, true);
    assert!(winter.effective_interval(care) > cooled.effective_interval(care));
}
