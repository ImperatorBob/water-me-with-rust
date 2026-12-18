//! Researched care catalogue for the built-in plant species.
//!
//! Watering/fertilizing intervals, water quality and health signs are
//! synthesised from horticultural extension sources (RHS, New York Botanical
//! Garden, Iowa State, Clemson, Wisconsin/Colorado Extension, The Spruce,
//! Scotts Miracle-Gro). Values are starting points, always user-overridable.
//!
//! Country + month influence the recommendation: the hemisphere flips the
//! seasons, and a monthly heat index shortens the interval when it is hot.
//!
//! Presentation is localizable: `Language` + `localized()` swap only text,
//! never care values. English has full per-species prose (`en`); French,
//! Spanish, Chinese and Tagalog use translated growth-form prose (`tier2`).
//! German (the researched source) is the fallback for unsupported languages.

mod en;
mod forms;
pub mod hardiness;
mod special;
mod species_es;
mod species_fr;
mod species_tl;
mod species_zh;
mod tier2;

pub use special::{
    default_task_factors as default_task_seasonal_factors,
    default_tasks as default_special_care_tasks, kind_instructions as special_care_instructions,
    kind_title as special_care_kind_title,
};

use crate::model::{LightLevel, Plant, PlantLocation, Season, SeasonalFactor, WateringSchedule};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaterQuality {
    /// Normal tap water is fine.
    #[default]
    Tap,
    /// Filtered / rainwater recommended.
    Filtered,
    /// Distilled or rainwater only (fluoride/chlorine sensitive).
    Distilled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Toxicity {
    /// Considered non-toxic to pets and children (ASPCA orientation).
    #[default]
    NonToxic,
    /// Mildly toxic or irritating sap (skin/mucous irritation, upset stomach).
    MildlyToxic,
    /// Toxic to pets and/or children if plant parts are eaten.
    Toxic,
}

impl Toxicity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NonToxic => "non_toxic",
            Self::MildlyToxic => "mildly_toxic",
            Self::Toxic => "toxic",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "non_toxic" | "non-toxic" | "safe" | "ungiftig" => Some(Self::NonToxic),
            "mildly_toxic" | "mildly-toxic" | "mild" | "leicht_giftig" => Some(Self::MildlyToxic),
            "toxic" | "giftig" => Some(Self::Toxic),
            _ => None,
        }
    }
}

/// Short localized toxicity label shown in the species picker and detail view.
/// Orientation only, not medical advice (sources: `docs/PLANT_CARE_RESEARCH.md`).
pub fn toxicity_label(level: Toxicity, language: Language) -> &'static str {
    let effective = match language {
        Language::UiOnly(_) => Language::En,
        other => other,
    };
    match effective {
        Language::De => match level {
            Toxicity::NonToxic => "Ungiftig",
            Toxicity::MildlyToxic => "Leicht giftig / reizend",
            Toxicity::Toxic => "Giftig für Haustiere/Kinder",
        },
        Language::En => match level {
            Toxicity::NonToxic => "Non-toxic",
            Toxicity::MildlyToxic => "Mildly toxic / irritating",
            Toxicity::Toxic => "Toxic to pets/children",
        },
        Language::Fr => match level {
            Toxicity::NonToxic => "Non toxique",
            Toxicity::MildlyToxic => "Légèrement toxique / irritant",
            Toxicity::Toxic => "Toxique pour les animaux/enfants",
        },
        Language::Es => match level {
            Toxicity::NonToxic => "No tóxico",
            Toxicity::MildlyToxic => "Ligeramente tóxico / irritante",
            Toxicity::Toxic => "Tóxico para mascotas/niños",
        },
        Language::Zh => match level {
            Toxicity::NonToxic => "无毒",
            Toxicity::MildlyToxic => "轻微毒性/刺激性",
            Toxicity::Toxic => "对宠物/儿童有毒",
        },
        Language::Tl => match level {
            Toxicity::NonToxic => "Hindi nakakalason",
            Toxicity::MildlyToxic => "Bahagyang nakakalason / nakakairita",
            Toxicity::Toxic => "Nakakalason sa mga alagang hayop/bata",
        },
        Language::UiOnly(_) => unreachable!("ui-only languages already map to English"),
    }
}

/// Short localized explanation with source orientation.
pub fn toxicity_note(level: Toxicity, language: Language) -> &'static str {
    let effective = match language {
        Language::UiOnly(_) => Language::En,
        other => other,
    };
    match effective {
        Language::De => match level {
            Toxicity::NonToxic => "Gilt als ungiftig für Haustiere und Kinder (ASPCA-Orientierung); trotzdem nicht als Futter anbieten.",
            Toxicity::MildlyToxic => "Leicht giftig oder reizend: Haut-/Schleimhautreizung oder Magen-Darm-Beschwerden möglich. Von Haustieren und Kleinkindern fernhalten (ASPCA-Orientierung).",
            Toxicity::Toxic => "Giftig für Haustiere und/oder Kinder: Pflanzenteile nicht essen lassen und außer Reichweite halten. Bei Symptomen Tierarzt/Arzt kontaktieren (ASPCA-Orientierung, kein medizinischer Rat).",
        },
        Language::En => match level {
            Toxicity::NonToxic => "Considered non-toxic to pets and children (ASPCA orientation); do not offer plant parts as food.",
            Toxicity::MildlyToxic => "Mildly toxic or irritating: skin/mucous irritation or stomach upset possible. Keep away from pets and small children (ASPCA orientation).",
            Toxicity::Toxic => "Toxic to pets and/or children: do not let them eat plant parts and keep out of reach. Contact a vet/doctor if symptoms occur (ASPCA orientation, not medical advice).",
        },
        Language::Fr => match level {
            Toxicity::NonToxic => "Considérée comme non toxique pour les animaux et les enfants (orientation ASPCA) ; ne pas proposer les parties de la plante comme nourriture.",
            Toxicity::MildlyToxic => "Légèrement toxique ou irritant : irritation de la peau/des muqueuses ou troubles digestifs possibles. Tenir à l'écart des animaux et des jeunes enfants (orientation ASPCA).",
            Toxicity::Toxic => "Toxique pour les animaux et/ou les enfants : ne pas laisser manger les parties de la plante et garder hors de portée. Consulter un vétérinaire/un médecin en cas de symptômes (orientation ASPCA, pas un avis médical).",
        },
        Language::Es => match level {
            Toxicity::NonToxic => "Se considera no tóxico para mascotas y niños (orientación ASPCA); no ofrecer partes de la planta como alimento.",
            Toxicity::MildlyToxic => "Ligeramente tóxico o irritante: posible irritación de piel/mucosas o malestar digestivo. Mantener lejos de mascotas y niños pequeños (orientación ASPCA).",
            Toxicity::Toxic => "Tóxico para mascotas y/o niños: no dejar que coman partes de la planta y mantener fuera de su alcance. Consultar al veterinario/médico si aparecen síntomas (orientación ASPCA, no es consejo médico).",
        },
        Language::Zh => match level {
            Toxicity::NonToxic => "一般认为对宠物和儿童无毒（ASPCA 参考）；仍不要把植物部分当作食物喂食。",
            Toxicity::MildlyToxic => "轻微有毒或刺激性：可能引起皮肤/黏膜刺激或肠胃不适。请让宠物和幼儿远离（ASPCA 参考）。",
            Toxicity::Toxic => "对宠物和/或儿童有毒：不要让宠物或儿童食用植物部分，并放在够不到的地方。如出现症状请联系兽医/医生（ASPCA 参考，非医疗建议）。",
        },
        Language::Tl => match level {
            Toxicity::NonToxic => "Itinuturing na hindi nakakalason sa mga alagang hayop at bata (ASPCA reference); huwag pa ring ipakain ang bahagi ng halaman.",
            Toxicity::MildlyToxic => "Bahagyang nakakalason o nakakairita: maaaring magdulot ng pangangati sa balat/mukosa o pananakit ng tiyan. Ilayo sa mga alagang hayop at maliliit na bata (ASPCA reference).",
            Toxicity::Toxic => "Nakakalason sa mga alagang hayop at/o bata: huwag hayaang kumain ng bahagi ng halaman at ilayo sa abot. Makipag-ugnayan sa beterinaryo/doktor kapag may sintomas (ASPCA reference, hindi medikal na payo).",
        },
        Language::UiOnly(_) => unreachable!("ui-only languages already map to English"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hemisphere {
    #[default]
    North,
    South,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClimateBand {
    /// Distinct seasons, moderate summer heat (default).
    #[default]
    Temperate,
    /// Near the equator: weak seasons, steady warmth.
    Tropical,
    /// Hot/dry: stronger heat effect.
    Arid,
}

#[derive(Debug, Clone, Copy)]
pub struct SpeciesCare {
    pub key: &'static str,
    pub display_name: &'static str,
    pub botanical_name: &'static str,
    pub aliases: &'static [&'static str],
    pub light: LightLevel,
    /// Base interval in days (temperate spring/autumn).
    pub watering_interval_days: u32,
    pub amount_ml: u32,
    pub summer_multiplier: f64,
    pub winter_multiplier: f64,
    /// `None` = no regular feeding.
    pub fertilizer_interval_days: Option<u32>,
    pub water_quality: WaterQuality,
    pub care_notes: &'static str,
    pub health_signs: &'static str,
    /// Orientation for pet/child safety; not medical advice. Sources live in
    /// `docs/PLANT_CARE_RESEARCH.md`.
    pub toxicity: Toxicity,
}

/// Growth form of a species. For the extended catalogue entries the
/// care values are **conservative group defaults** derived from horticultural
/// extension guidance for that growth form, not invented per-species numbers.
/// Sources and the derivation rules are documented in
/// `docs/PLANT_CARE_RESEARCH.md`. Every value stays user-overridable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrowthForm {
    Foliage,
    Aroid,
    Succulent,
    Cactus,
    Carnivorous,
    Herb,
    Vegetable,
    Bulb,
    Citrus,
    Fern,
    Palm,
    Orchid,
    Flowering,
    Woody,
}

impl GrowthForm {
    /// Stable index for the translated `tier2::*_FORMS` tables. The order is
    /// documented in `catalog/tier2.rs`; a test asserts all 14 tables match.
    const fn index(self) -> usize {
        match self {
            GrowthForm::Foliage => 0,
            GrowthForm::Aroid => 1,
            GrowthForm::Succulent => 2,
            GrowthForm::Cactus => 3,
            GrowthForm::Carnivorous => 4,
            GrowthForm::Herb => 5,
            GrowthForm::Vegetable => 6,
            GrowthForm::Bulb => 7,
            GrowthForm::Citrus => 8,
            GrowthForm::Fern => 9,
            GrowthForm::Palm => 10,
            GrowthForm::Orchid => 11,
            GrowthForm::Flowering => 12,
            GrowthForm::Woody => 13,
        }
    }
}

struct CareDefaults {
    light: LightLevel,
    interval_days: u32,
    amount_ml: u32,
    summer: f64,
    winter: f64,
    fert: Option<u32>,
    water: WaterQuality,
    notes: &'static str,
    signs: &'static str,
}

impl GrowthForm {
    const fn defaults(self) -> CareDefaults {
        match self {
            GrowthForm::Foliage => CareDefaults {
                light: LightLevel::Indirect,
                interval_days: 7,
                amount_ml: 250,
                summer: 0.85,
                winter: 1.7,
                fert: Some(30),
                water: WaterQuality::Tap,
                notes: "Hell-indirekt, gleichmäßig leicht feucht halten; obere 1-2 cm antrocknen lassen, keine Staunässe. Im Winter seltener gießen und nicht düngen. Alle 4 Wochen schwach düngen. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Nummer größer, lockere Erde.",
                signs: "Gelbe Blätter bei nasser Erde = Überwässerung; braune Spitzen = trockene Luft oder Salze; hängende Blätter = Durst; blasse Blätter = zu wenig Licht.",
            },
            GrowthForm::Aroid => CareDefaults {
                light: LightLevel::Indirect,
                interval_days: 7,
                amount_ml: 300,
                summer: 0.85,
                winter: 1.8,
                fert: Some(30),
                water: WaterQuality::Tap,
                notes: "Hohe Luftfeuchte, Kletterhilfe oder Moosstab, Blätter gelegentlich abwischen. Obere 1-2 cm antrocknen lassen, keine Staunässe; im Winter seltener. Alle 4 Wochen schwach düngen. Umtopfen: alle 2 Jahre im Frühjahr, grobe drainierende Erde und den Stab erneuern.",
                signs: "Gelbe Blätter = zu nass; braune Ränder = trockene Luft; kleine, ungeteilte Blätter = zu wenig Licht; schwarze weiche Stiele = Wurzelfäule.",
            },
            GrowthForm::Succulent => CareDefaults {
                light: LightLevel::Direct,
                interval_days: 14,
                amount_ml: 120,
                summer: 0.7,
                winter: 1.8,
                fert: Some(90),
                water: WaterQuality::Tap,
                notes: "Substrat zwischen den Gaben komplett trocknen lassen; im Winter nur alle 4-6 Wochen. Sehr hell, keine Staunässe (Fäulnis), kein Wasser in der Rosette. 2-3x in der Wachstumszeit mit Sukkulentendünger. Umtopfen: alle 2-3 Jahre im Frühjahr in Kakteenerde, flacher Topf, nur eine Nummer größer; danach einige Tage trocken halten.",
                signs: "Weiche, glasige Blätter = Überwässerung; geschrumpfte Blätter = Durst; blasse, vergeilte Rosetten = zu wenig Licht; braune Spitzen = Sonnenbrand oder Salze.",
            },
            GrowthForm::Cactus => CareDefaults {
                light: LightLevel::Direct,
                interval_days: 21,
                amount_ml: 100,
                summer: 0.5,
                winter: 1.5,
                fert: Some(90),
                water: WaterQuality::Tap,
                notes: "Nur gießen, wenn das Substrat völlig trocken ist; Winterruhe fast ohne Wasser. Vollsonnig, mineralisches Substrat. 1-2x in der Wachstumszeit mit Kaktusdünger. Umtopfen: alle 3-4 Jahre im Frühjahr, nur eine Nummer größer, mit Handschuhen; danach eine Woche trocken halten.",
                signs: "Weiche oder schwarze Stellen = Fäule; geschrumpfte Haut = Durst; gelbes, langgezogenes Wachstum = zu wenig Licht; keine Blüten = fehlende Winterruhe.",
            },
            GrowthForm::Carnivorous => CareDefaults {
                light: LightLevel::Bright,
                interval_days: 3,
                amount_ml: 100,
                summer: 0.9,
                winter: 1.3,
                fert: None,
                water: WaterQuality::Distilled,
                notes: "NUR destilliertes Wasser oder Regenwasser - Leitungswasser tötet die Pflanze. Topf in 1-2 cm Wasser stellen, nie austrocknen lassen. Nährstoffarmes Substrat (Torf/Kokos + Quarzsand), NIEMALS düngen, Fallen nicht zum Spaß auslösen. Sehr hell. Winterruhe kühl und trockener. Umtopfen: alle 2-3 Jahre im zeitigen Frühjahr in frisches nährstoffarmes Substrat, keine Blumenerde.",
                signs: "Schwarze, faulige Blätter = zu nass oder falsches Wasser; braune Fallen = natürliche Alterung oder zu trockene Luft; keine neuen Fallen = zu wenig Licht oder fehlende Winterruhe; bleiche Rosette = Mineralien im Wasser.",
            },
            GrowthForm::Herb => CareDefaults {
                light: LightLevel::Bright,
                interval_days: 3,
                amount_ml: 150,
                summer: 0.85,
                winter: 1.3,
                fert: Some(21),
                water: WaterQuality::Tap,
                notes: "Regelmäßig gießen, obere Schicht nie ganz austrocknen lassen, aber keine Staunässe. Sonnig und warm, Triebspitzen regelmäßig ernten, damit die Pflanze buschig bleibt. Alle 2-3 Wochen schwach düngen. Umtopfen: bei Bedarf im Frühjahr, eine Nummer größer, lockere Kräutererde; einjährige Arten jedes Jahr neu aussäen.",
                signs: "Welke Blätter bei trockener Erde = Durst; gelbe Blätter = Staunässe oder Nährstoffmangel; vergeilte, lange Triebe = zu wenig Licht; braune Blattspitzen = Sonnenbrand oder Salz.",
            },
            GrowthForm::Vegetable => CareDefaults {
                light: LightLevel::Direct,
                interval_days: 4,
                amount_ml: 300,
                summer: 0.8,
                winter: 1.4,
                fert: Some(14),
                water: WaterQuality::Tap,
                notes: "Gleichmäßig feucht, in Wachstums- und Fruchtphase eher mehr, aber keine Staunässe. Vollsonnig, warm, alle 1-2 Wochen düngen. Umtopfen: Jungpflanzen in einen ausreichend großen Topf/Kübel setzen, eine Nummer größer, nahrhafte lockere Erde; danach gründlich angießen.",
                signs: "Gelbe Blätter = Nährstoffmangel oder zu nass; welk bei nasser Erde = Wurzelfäule; braune Ränder = Trockenheit oder Sonnenbrand; keine Früchte = zu wenig Licht oder fehlende Bestäubung.",
            },
            GrowthForm::Bulb => CareDefaults {
                light: LightLevel::Direct,
                interval_days: 7,
                amount_ml: 200,
                summer: 0.8,
                winter: 1.5,
                fert: Some(30),
                water: WaterQuality::Tap,
                notes: "Mäßig gießen, obere Schicht antrocknen lassen - Zwiebeln vertragen keine Staunässe. Wenn die Blätter einziehen, Gießen einstellen (Ernte-/Ruhephase). Vollsonnig, alle 2-3 Wochen schwach düngen. Umtopfen: Zwiebeln oder Brutzwiebeln im Herbst/Frühjahr in lockere, sandige Erde setzen, Spitze knapp über der Erde.",
                signs: "Weiche, stinkende Zwiebel = Fäule durch Staunässe; gelbe, schlaffe Blätter = zu nass oder Nährstoffmangel; vorzeitiges Schossen = Stress durch Trockenheit/Hitze; kleine Zwiebeln = zu wenig Licht oder zu dichter Stand.",
            },
            GrowthForm::Citrus => CareDefaults {
                light: LightLevel::Direct,
                interval_days: 5,
                amount_ml: 400,
                summer: 0.8,
                winter: 1.6,
                fert: Some(14),
                water: WaterQuality::Filtered,
                notes: "Sehr hell bis vollsonnig, im Sommer draußen, im Winter kühl (5-10 C) und hell; Umzug langsam akklimatisieren. Gleichmäßig feucht, aber keine Staunässe - obere 2 cm antrocknen lassen. Weiches/destilliertes Wasser (salzempfindlich). März bis September alle 1-2 Wochen mit Zitrusdünger, im Winter stark reduzieren. Umtopfen: alle 3-4 Jahre im Frühjahr, nur eine Nummer größer, Zitruserde, Wurzelhals nicht tiefer setzen.",
                signs: "Gelbe Blätter mit grünen Adern = Eisenmangel durch hartes Wasser; Blattabwurf = Kälte, Zugluft oder Standortwechsel; klebrige Blätter = Blatt- oder Schildläuse; keine Früchte = zu wenig Licht.",
            },
            GrowthForm::Fern => CareDefaults {
                light: LightLevel::Indirect,
                interval_days: 3,
                amount_ml: 200,
                summer: 0.8,
                winter: 1.4,
                fert: Some(30),
                water: WaterQuality::Filtered,
                notes: "Gleichmäßig feucht, nie ganz austrocknen; hohe Luftfeuchte, regelmäßig mit weichem Wasser besprühen. Hell-indirekt, keine direkte Sonne. Alle 4-6 Wochen schwach düngen, im Winter gar nicht. Umtopfen: alle 1-2 Jahre im Frühjahr, humose lockere Erde; dabei lässt sich der Horst teilen.",
                signs: "Braune, knusprige Fiederblättchen = trockene Luft oder Salze; graue, schlaffe Wedel = komplett ausgetrocknet; gelbe Wedel = Staunässe; Blattfall = zu dunkel oder Zugluft.",
            },
            GrowthForm::Palm => CareDefaults {
                light: LightLevel::Indirect,
                interval_days: 7,
                amount_ml: 300,
                summer: 0.8,
                winter: 1.6,
                fert: Some(30),
                water: WaterQuality::Filtered,
                notes: "Gleichmäßig feucht, vor dem nächsten Gießen die Oberfläche antrocknen lassen und bis unten durchspülen (spült Salze aus). Hell-indirekt, weiches Wasser, Wedel gelegentlich abduschen gegen Spinnmilben. Im Sommer alle 2-4 Wochen schwach düngen. Umtopfen: alle 2-3 Jahre im Frühjahr, nur eine Nummer größer, drainierende Palmenerde, nicht zu tief setzen - Palmen mögen keine Wurzelstörung.",
                signs: "Braune Blattspitzen = Salze/Fluorid, trockene Luft oder Zugluft; gelbe Wedel = zu nass oder Nährstoffmangel; Gespinste und gesprenkelte Blätter = Spinnmilben; braune untere Wedel = normal alternd.",
            },
            GrowthForm::Orchid => CareDefaults {
                light: LightLevel::Indirect,
                interval_days: 7,
                amount_ml: 150,
                summer: 0.85,
                winter: 1.3,
                fert: Some(14),
                water: WaterQuality::Filtered,
                notes: "In Rinde oder Sphagnum, NICHT in Blumenerde. Wöchentlich mit lauwarmem, weichem Wasser gründlich durchspülen und gut abtropfen lassen; keine Eiswürfel, kein enthärtetes Wasser, nie im Wasser stehen. Alle 2 Wochen schwach düngen. Umtopfen: alle 2-3 Jahre nach der Blüte in frische Rinde, sobald das Substrat verrottet und zu nass wird.",
                signs: "Welke, ledrige Blätter = Durst oder (häufiger) Wurzelfäule; gelbe Blätter = zu viel direktes Licht; silbrig-graue feste Wurzeln = gesund, braun-matschig = faul; keine Blüte = zu wenig Licht oder fehlende Nachtabsenkung.",
            },
            GrowthForm::Flowering => CareDefaults {
                light: LightLevel::Indirect,
                interval_days: 5,
                amount_ml: 150,
                summer: 0.9,
                winter: 1.3,
                fert: Some(14),
                water: WaterQuality::Filtered,
                notes: "Gleichmäßig feucht, aber keine Staunässe; hell-indirekt, keine direkte Mittagssonne. Während der Blüte alle 1-2 Wochen schwach düngen, danach reduzieren. Verblühtes regelmäßig entfernen. Umtopfen: alle 1-2 Jahre nach der Blüte/im Frühjahr, eine Nummer größer, lockere Erde; nach dem Umtopfen 2-3 Wochen nicht düngen.",
                signs: "Knospenabwurf = Trockenheit, Standortwechsel oder Zugluft; gelbe Blätter = Staunässe; blasse Blätter und keine Blüten = zu wenig Licht; braune Blattränder = trockene Luft oder Düngersalze.",
            },
            GrowthForm::Woody => CareDefaults {
                light: LightLevel::Bright,
                interval_days: 9,
                amount_ml: 350,
                summer: 0.85,
                winter: 1.8,
                fert: Some(30),
                water: WaterQuality::Tap,
                notes: "Hell bis vollsonnig, vor Kälte und Zugluft schützen. Mäßig gießen, obere 2-3 cm antrocknen lassen; im Winter deutlich seltener und nicht düngen. Im Sommer alle 2-4 Wochen düngen. Umtopfen: alle 2-3 Jahre im Frühjahr, eine Größe größer, schwere Erde für Standfestigkeit; Standortwechsel vermeiden (sonst Blattabwurf).",
                signs: "Plötzlicher Blattabwurf = Standortwechsel, Zugluft oder Kälte; gelbe Blätter = zu nass; braune, knusprige Ränder = trockene Luft oder Sonnenbrand; kahle, lange Triebe = zu wenig Licht.",
            },
        }
    }
}

/// Build a full `SpeciesCare` entry from a growth form; override methods below
/// allow per-species deviations without repeating 13 fields.
const fn grow(
    key: &'static str,
    display_name: &'static str,
    botanical_name: &'static str,
    aliases: &'static [&'static str],
    form: GrowthForm,
) -> SpeciesCare {
    let defaults = form.defaults();
    SpeciesCare {
        key,
        display_name,
        botanical_name,
        aliases,
        light: defaults.light,
        watering_interval_days: defaults.interval_days,
        amount_ml: defaults.amount_ml,
        summer_multiplier: defaults.summer,
        winter_multiplier: defaults.winter,
        fertilizer_interval_days: defaults.fert,
        water_quality: defaults.water,
        care_notes: defaults.notes,
        health_signs: defaults.signs,
        toxicity: Toxicity::NonToxic,
    }
}

impl SpeciesCare {
    const fn with_interval(mut self, days: u32) -> Self {
        self.watering_interval_days = days;
        self
    }
    const fn with_amount(mut self, ml: u32) -> Self {
        self.amount_ml = ml;
        self
    }
    const fn with_factors(mut self, summer: f64, winter: f64) -> Self {
        self.summer_multiplier = summer;
        self.winter_multiplier = winter;
        self
    }
    const fn with_fert(mut self, days: Option<u32>) -> Self {
        self.fertilizer_interval_days = days;
        self
    }
    const fn with_water(mut self, quality: WaterQuality) -> Self {
        self.water_quality = quality;
        self
    }
    const fn with_light(mut self, light: LightLevel) -> Self {
        self.light = light;
        self
    }
    const fn with_notes(mut self, notes: &'static str) -> Self {
        self.care_notes = notes;
        self
    }
    const fn with_signs(mut self, signs: &'static str) -> Self {
        self.health_signs = signs;
        self
    }
    const fn with_toxicity(mut self, toxicity: Toxicity) -> Self {
        self.toxicity = toxicity;
        self
    }
}

/// 201 care profiles (50 with own species-specific DE/EN prose, 151 derived
/// from growth-form defaults via `grow()`). Entries 1-26 are the originally
/// researched profiles; entries 102-201 were added in #16 (12 with own
/// DE/EN notes, the rest conservative growth-form defaults). See the research
/// doc for sources.
pub static CATALOG: &[SpeciesCare] = &[
    SpeciesCare {
        key: "monstera",
        toxicity: Toxicity::Toxic,
        display_name: "Monstera",
        botanical_name: "Monstera deliciosa",
        aliases: &["Fensterblatt", "Swiss Cheese Plant", "Monstera deliciosa"],
        light: LightLevel::Indirect,
        watering_interval_days: 7,
        amount_ml: 400,
        summer_multiplier: 0.9,
        winter_multiplier: 2.2,
        fertilizer_interval_days: Some(14),
        water_quality: WaterQuality::Tap,
        care_notes: "Hell, aber keine direkte Sonne. Erst gießen, wenn die oberen 2-3 cm Erde trocken sind; dann gründlich wässern und Staunässe vermeiden. Im Winter deutlich seltener. Blätter regelmäßig abwischen. Während des Wachstums alle 2 Wochen hälftig düngen. Umtopfen: alle 2 Jahre im Frühjahr, eine Nummer größer, grobe drainierende Erde und den Moosstab erneuern.",
        health_signs: "Hängende oder eingerollte Blätter = Durst; gelbe untere Blätter bei feuchter Erde = zu viel Wasser; braune Spitzen = trockene Luft oder Salzrückstände; neue Blätter ohne Schlitze = zu wenig Licht.",
    },
    SpeciesCare {
        key: "sansevieria",
        toxicity: Toxicity::MildlyToxic,
        display_name: "Bogenhanf",
        botanical_name: "Dracaena trifasciata (früher Sansevieria)",
        aliases: &["Sansevieria", "Schwiegermutterzunge", "Snake Plant", "Dracaena trifasciata"],
        light: LightLevel::Low,
        watering_interval_days: 21,
        amount_ml: 200,
        summer_multiplier: 0.8,
        winter_multiplier: 1.9,
        fertilizer_interval_days: Some(60),
        water_quality: WaterQuality::Distilled,
        care_notes: "Erst gießen, wenn das Substrat komplett durchgetrocknet ist; kein Wasser in der Blattrosette stehen lassen (Fäulnis). Verträgt trockene Luft und wenig Licht. Im Winter nur alle 4-8 Wochen. Als Dracaena fluoridempfindlich: destilliertes Wasser oder Regenwasser verwenden. Nur in der Wachstumszeit düngen, halbe Dosis. Umtopfen: nur alle 3-4 Jahre im Frühjahr, flacher Topf mit Kakteenerde; die Wurzeln dürfen ruhig eng stehen.",
        health_signs: "Weiche, gelbe oder umknickende Blätter = Überwässerung/Wurzelfäule; runzelige, eingerollte Blätter = Durst; braune Spitzen = unregelmäßiges Gießen, Leitungswasser oder zu viel Dünger.",
    },
    SpeciesCare {
        key: "ficus",
        toxicity: Toxicity::MildlyToxic,
        display_name: "Gummibaum",
        botanical_name: "Ficus elastica",
        aliases: &["Ficus elastica", "Rubber Plant", "Gummifeige"],
        light: LightLevel::Bright,
        watering_interval_days: 9,
        amount_ml: 350,
        summer_multiplier: 0.85,
        winter_multiplier: 1.9,
        fertilizer_interval_days: Some(14),
        water_quality: WaterQuality::Tap,
        care_notes: "Gleichmäßig leicht feucht halten, aber nicht nass: vor dem nächsten Gießen die oberen 2-3 cm antrocknen lassen. Hell-indirekt, vor Kälte und Zugluft schützen. Blätter gelegentlich feucht abwischen. Im Winter alle 2-3 Wochen gießen und nicht düngen. Milchsaft reizt die Haut und ist für Haustiere giftig. Umtopfen: alle 2 Jahre im Frühjahr, eine Größe größer; danach 4-6 Wochen nicht düngen.",
        health_signs: "Gelbe Blätter bei nasser Erde = zu viel Wasser; Blattabwurf = zu wenig Licht, Kälte oder Zugluft; eingerollte Blätter = Durst; matte Blätter = Staub oder Lichtmangel.",
    },
    SpeciesCare {
        key: "pothos",
        toxicity: Toxicity::Toxic,
        display_name: "Efeutute",
        botanical_name: "Epipremnum aureum",
        aliases: &["Pothos", "Epipremnum aureum", "Devil's Ivy", "Goldranke"],
        light: LightLevel::Indirect,
        watering_interval_days: 8,
        amount_ml: 250,
        summer_multiplier: 0.85,
        winter_multiplier: 1.8,
        fertilizer_interval_days: Some(30),
        water_quality: WaterQuality::Tap,
        care_notes: "Obere 1-2 cm Erde antrocknen lassen, dann gründlich gießen; verträgt gelegentliches Vergessen. Hell bis halbschattig, keine direkte Mittagssonne. Im Winter seltener. Alle 4-8 Wochen schwach düngen. Für Haustiere giftig. Umtopfen: alle 2 Jahre im Frühjahr, eine Größe größer; Stecklinge bewurzeln leicht in Wasser.",
        health_signs: "Gelbe Blätter bei feuchter Erde = Überwässerung; knusprig-braune Blätter = zu trocken oder zu viel Sonne; blasse, kleine Blätter = Nährstoffmangel; schwarze, weiche Stiele = Wurzelfäule.",
    },
    SpeciesCare {
        key: "spider-plant",
        toxicity: Toxicity::NonToxic,
        display_name: "Grünlilie",
        botanical_name: "Chlorophytum comosum",
        aliases: &["Grünlilie", "Spider Plant", "Chlorophytum", "Fliegender Holländer"],
        light: LightLevel::Indirect,
        watering_interval_days: 7,
        amount_ml: 200,
        summer_multiplier: 0.8,
        winter_multiplier: 1.6,
        fertilizer_interval_days: Some(30),
        water_quality: WaterQuality::Distilled,
        care_notes: "Nur destilliertes Wasser oder Regenwasser: Fluorid/Chlor aus Leitungswasser verursacht braune Blattspitzen. Gleichmäßig leicht feucht halten, im Winter etwas trockener. Bildet an Ausläufern Kindel. Nur schwach düngen - zu viel Dünger verursacht ebenfalls braune Spitzen. Umtopfen: etwa jährlich im Frühjahr (die fleischigen Wurzeln sprengen sonst den Topf); Kindel dabei abtrennen.",
        health_signs: "Braune Spitzen = Leitungswasser, trockene Heizungsluft oder zu viel Dünger; blasse/schlaffe Blätter = Durst; gelbe, matschige Blätter = Staunässe; braune Streifen im Winter = zu viel Wasser während der Ruhephase.",
    },
    SpeciesCare {
        key: "cactus",
        toxicity: Toxicity::NonToxic,
        display_name: "Kaktus",
        botanical_name: "Cactaceae",
        aliases: &["Cactus", "Kaktee", "Cactaceae"],
        light: LightLevel::Direct,
        watering_interval_days: 30,
        amount_ml: 120,
        summer_multiplier: 0.5,
        winter_multiplier: 1.5,
        fertilizer_interval_days: Some(90),
        water_quality: WaterQuality::Tap,
        care_notes: "Nur gießen, wenn das Substrat völlig trocken ist; dann durchdringend wässern und vollständig abtrocknen lassen. Vollsonnig. Winterruhe von Oktober bis Februar: fast kein Wasser und kein Dünger. 1-2x in der Wachstumszeit mit Kaktusdünger. Umtopfen: alle 3-4 Jahre im Frühjahr in Kakteensubstrat, nur eine Nummer größer; danach eine Woche trocken halten.",
        health_signs: "Weiche, glasige oder schwarze Stellen = Fäule durch zu viel Wasser; geschrumpfte, eingefallene Haut = Durst; blasses, langgezogenes Wachstum (Vergeilen) = zu wenig Licht.",
    },
    SpeciesCare {
        key: "peace-lily",
        toxicity: Toxicity::Toxic,
        display_name: "Einblatt",
        botanical_name: "Spathiphyllum wallisii",
        aliases: &["Peace Lily", "Spathiphyllum", "Friedenslilie", "Blattfahne"],
        light: LightLevel::Indirect,
        watering_interval_days: 6,
        amount_ml: 300,
        summer_multiplier: 0.85,
        winter_multiplier: 1.7,
        fertilizer_interval_days: Some(42),
        water_quality: WaterQuality::Distilled,
        care_notes: "Gefiltertes oder destilliertes Wasser verwenden - Fluorid/Chlor verursacht braune Blattspitzen. Gleichmäßig feucht halten, hohe Luftfeuchte, keine direkte Sonne. Die weißen 'Blüten' sind Hochblätter. Alle 6 Wochen schwach düngen, im Winter gar nicht. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Größe größer; danach gründlich angießen.",
        health_signs: "Dramatisch hängende Blätter = akuter Durst (erholt sich schnell nach dem Gießen); braune Spitzen = Leitungswasser oder zu viel Dünger; gelbe Blätter = Staunässe; keine Blüten = zu wenig Licht.",
    },
    SpeciesCare {
        key: "aloe",
        toxicity: Toxicity::MildlyToxic,
        display_name: "Aloe Vera",
        botanical_name: "Aloe barbadensis (Aloe vera)",
        aliases: &["Aloe", "Aloe barbadensis", "Echte Aloe", "Aloe vera"],
        light: LightLevel::Bright,
        watering_interval_days: 21,
        amount_ml: 150,
        summer_multiplier: 0.75,
        winter_multiplier: 1.8,
        fertilizer_interval_days: Some(180),
        water_quality: WaterQuality::Tap,
        care_notes: "Substrat zwischen den Gaben komplett durchtrocknen lassen, dann gründlich wässern. Sehr hell bis sonnig, nicht unter 10 C. Winterruhe: fast kein Wasser, nicht düngen. Höchstens 1-2x pro Jahr im Frühjahr/Sommer mit Sukkulentendünger. Umtopfen: alle 2-3 Jahre im Frühjahr in Sukkulentenerde, flacher Topf; Kindel können abgetrennt werden.",
        health_signs: "Matschige, glasige Blätter = Überwässerung; dünne, eingefallene Blätter = Durst; rötlich-braune Verfärbung = zu viel Sonne oder Trockenstress; braune Spitzen = unregelmäßiges Gießen.",
    },
    SpeciesCare {
        key: "calathea",
        toxicity: Toxicity::NonToxic,
        display_name: "Calathea",
        botanical_name: "Calathea spp. (Korbmarante)",
        aliases: &["Korbmarante", "Calathea orbifolia", "Calathea makoyana"],
        light: LightLevel::Indirect,
        watering_interval_days: 6,
        amount_ml: 250,
        summer_multiplier: 0.8,
        winter_multiplier: 1.5,
        fertilizer_interval_days: Some(30),
        water_quality: WaterQuality::Distilled,
        care_notes: "Nur destilliertes Wasser oder Regenwasser (Fluorid/Salze -> braune Blattspitzen). Gleichmäßig feucht, aber keine Staunässe; Luftfeuchte über 60 %, keine direkte Sonne. Blätter rollen sich abends ein und strecken sich morgens - das ist normal. Alle 4 Wochen schwach düngen. Umtopfen: alle 1-2 Jahre im Frühjahr, lockere humose Erde, Topf nicht zu groß wählen.",
        health_signs: "Braune, knusprige Blattreander = trockene Luft oder Leitungswasser; tagsüber eingerollte Blätter = Durst/Hitze; gelbe Blätter = Staunässe; keine Blattbewegung = zu wenig Licht oder Stress.",
    },
    SpeciesCare {
        key: "maranta",
        toxicity: Toxicity::NonToxic,
        display_name: "Gebetspflanze",
        botanical_name: "Maranta leuconeura",
        aliases: &["Maranta", "Prayer Plant", "Herringbone Plant"],
        light: LightLevel::Indirect,
        watering_interval_days: 6,
        amount_ml: 200,
        summer_multiplier: 0.8,
        winter_multiplier: 1.5,
        fertilizer_interval_days: Some(30),
        water_quality: WaterQuality::Distilled,
        care_notes: "Wie die Calathea: destilliertes Wasser, gleichmäßig feucht, hohe Luftfeuchte. Die Blätter falten sich abends zusammen ('Gebet') und öffnen sich morgens. Hell-indirekt, keine direkte Sonne. Schwach düngen. Umtopfen: alle 1-2 Jahre im Frühjahr, eher flacher Topf mit lockerer Erde.",
        health_signs: "Braune Spitzen = trockene Luft oder Salze im Wasser; blasse, ausgebleichte Blätter = zu viel Sonne; schlaffe Blätter = Durst oder Staunässe; keine Blattbewegung = zu dunkel.",
    },
    SpeciesCare {
        key: "fiddle-leaf-fig",
        toxicity: Toxicity::MildlyToxic,
        display_name: "Geigenfeige",
        botanical_name: "Ficus lyrata",
        aliases: &["Ficus lyrata", "Fiddle Leaf Fig", "Geigenblatt"],
        light: LightLevel::Bright,
        watering_interval_days: 7,
        amount_ml: 500,
        summer_multiplier: 0.85,
        winter_multiplier: 1.8,
        fertilizer_interval_days: Some(14),
        water_quality: WaterQuality::Tap,
        care_notes: "Obere 2-5 cm Erde antrocknen lassen, dann gründlich gießen bis Wasser unten abläuft; Untersetzer leeren. Sehr hell, aber keine direkte Mittagssonne. Mag keine Standortwechsel und keine Zugluft. Im Sommer alle 2 Wochen düngen. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Größe größer, schwere Erde für Standfestigkeit.",
        health_signs: "Braune Flecken und Blattabwurf bei nasser Erde = Überwässerung; knusprige braune Ränder = zu trocken; gelbe Blätter = Nährstoffmangel oder Zugluft; plötzlicher Blattabwurf = Standortwechsel.",
    },
    SpeciesCare {
        key: "dragon-tree",
        toxicity: Toxicity::MildlyToxic,
        display_name: "Drachenbaum",
        botanical_name: "Dracaena marginata",
        aliases: &["Dracaena marginata", "Madagascar Dragon Tree", "Drachenlilie"],
        light: LightLevel::Bright,
        watering_interval_days: 12,
        amount_ml: 300,
        summer_multiplier: 0.75,
        winter_multiplier: 1.8,
        fertilizer_interval_days: Some(30),
        water_quality: WaterQuality::Distilled,
        care_notes: "Fluoridempfindlich (wie alle Dracaena): destilliertes Wasser oder Regenwasser, sonst verfärben sich die Blattspitzen. Obere ca. 5 cm Substrat trocknen lassen, dann gründlich gießen; im Winter deutlich seltener. Hell-indirekt. Schwach düngen. Umtopfen: alle 2-3 Jahre im Frühjahr, gut drainierende Erde mit wenig Perlit.",
        health_signs: "Braune oder gelbe Blattspitzen = Fluorid/Salze im Leitungswasser oder trockene Luft; gelbe untere Blätter = normal oder zu nass; weicher Stamm = Wurzelfäule durch Staunässe.",
    },
    SpeciesCare {
        key: "zz-plant",
        toxicity: Toxicity::MildlyToxic,
        display_name: "Glücksfeder",
        botanical_name: "Zamioculcas zamiifolia",
        aliases: &["Zamioculcas", "ZZ-Pflanze", "ZZ Plant", "Zanzibar Gem"],
        light: LightLevel::Low,
        watering_interval_days: 21,
        amount_ml: 200,
        summer_multiplier: 0.8,
        winter_multiplier: 2.0,
        fertilizer_interval_days: Some(60),
        water_quality: WaterQuality::Tap,
        care_notes: "Erst gießen, wenn das Substrat komplett durchgetrocknet ist (Sommer alle 2-4 Wochen, Winter alle 4-6 Wochen). Die Rhizome speichern Wasser - Überwässerung ist das größte Risiko. Verträgt auch wenig Licht. Selten schwach düngen. Milchsaft reizt die Haut und ist für Haustiere giftig. Umtopfen: alle 3-4 Jahre im Frühjahr, nur eine Nummer größer, sehr drainierende Erde.",
        health_signs: "Gelbe, weiche Blätter = Überwässerung/Wurzelfäule; runzelige Blättchen = Durst; kein Neuaustrieb = zu wenig Licht; braune Flecken = Kälte oder Sonnenbrand.",
    },
    SpeciesCare {
        key: "pilea",
        toxicity: Toxicity::NonToxic,
        display_name: "Ufopflanze",
        botanical_name: "Pilea peperomioides",
        aliases: &["Pilea", "Chinese Money Plant", "Pfannkuchenpflanze", "Missionary Plant"],
        light: LightLevel::Bright,
        watering_interval_days: 7,
        amount_ml: 150,
        summer_multiplier: 0.8,
        winter_multiplier: 1.6,
        fertilizer_interval_days: Some(60),
        water_quality: WaterQuality::Tap,
        care_notes: "Gießen, wenn die Erde trocken ist (Sommer wöchentlich, Winter alle 2 Wochen). Hell-indirekt, Topf gelegentlich drehen, damit der Stiel gerade wächst. Bildet Ableger ('Pups'), die sich abtrennen lassen. Sparsam düngen. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Größe größer, gut drainierende Erde.",
        health_signs: "Hängende, weiche Blätter = Überwässerung; blasse, vergeilte Stiele = zu wenig Licht; braune Flecken = direkte Mittagssonne; kleine Blätter = Nährstoffmangel.",
    },
    SpeciesCare {
        key: "jade-plant",
        toxicity: Toxicity::MildlyToxic,
        display_name: "Geldbaum",
        botanical_name: "Crassula ovata",
        aliases: &["Crassula", "Jade Plant", "Pfennigbaum", "Dickblatt"],
        light: LightLevel::Direct,
        watering_interval_days: 14,
        amount_ml: 150,
        summer_multiplier: 0.7,
        winter_multiplier: 2.0,
        fertilizer_interval_days: Some(90),
        water_quality: WaterQuality::Tap,
        care_notes: "Substrat zwischen den Gaben komplett trocknen lassen; im Winter nur etwa monatlich. Vollsonnig und eher kühl im Winter. 2-3x in der Wachstumszeit mit Sukkulentendünger. Umtopfen: alle 2-3 Jahre im Frühjahr in Kakteenerde, schwerer Topf wegen der Standfestigkeit; danach einige Tage nicht gießen.",
        health_signs: "Weiche, glasige oder durchscheinende Blätter = Überwässerung; geschrumpfte, runzelige Blätter = Durst; Blattabwurf = Kälte, Zugluft oder plötzlicher Standortwechsel.",
    },
    SpeciesCare {
        key: "crassula-swaziensis",
        toxicity: Toxicity::MildlyToxic,
        display_name: "Samt-Geldbaum",
        botanical_name: "Crassula swaziensis",
        aliases: &[
            "Money Stonecrop",
            "Swati Crassula",
            "Swazieplakkie",
            "Crassula swaziensis",
        ],
        light: LightLevel::Direct,
        watering_interval_days: 14,
        amount_ml: 100,
        summer_multiplier: 0.75,
        winter_multiplier: 2.0,
        fertilizer_interval_days: Some(30),
        water_quality: WaterQuality::Tap,
        care_notes: "Substrat zwischen den Gaben komplett austrocknen lassen; von Frühjahr bis Herbst mäßig gießen, im Winter nur sparsam. Blätter nicht von oben benetzen - zu viel Wasser und schlechter Abfluss führen zu Wurzelfäule und rostfleckigen Blättern. Hell bis vollsonnig; verträgt Hitze und mäßigen Frost. In der Wachstumszeit monatlich schwach mit ausgewogenem Flüssigdünger düngen, im Winter nicht. Vermehrung über Kopf- oder Blattstecklinge im Frühjahr/Sommer. Umtopfen: alle 2-3 Jahre im Frühjahr in gut drainierende Kakteenerde, flacher Topf; danach einige Tage nicht gießen.",
        health_signs: "Weiche, glasige oder matschige Blätter = Überwässerung/Wurzelfäule; rostähnliche Flecken = Staunässe; runzelige, dünne Blätter = Durst; rötlich-purpurne Blätter = Hitze- oder Trockenstress (meist harmlos); klebrige Blätter oder weißer Flaum = Blattläuse oder Wollläuse.",
    },
    SpeciesCare {
        key: "holiday-cactus",
        toxicity: Toxicity::NonToxic,
        display_name: "Weihnachtskaktus",
        botanical_name: "Schlumbergera truncata",
        aliases: &["Schlumbergera", "Thanksgiving Cactus", "Christmas Cactus", "Osterkaktus"],
        light: LightLevel::Indirect,
        watering_interval_days: 10,
        amount_ml: 150,
        summer_multiplier: 0.8,
        winter_multiplier: 1.3,
        fertilizer_interval_days: Some(21),
        water_quality: WaterQuality::Tap,
        care_notes: "Während Knospen- und Blütenzeit gleichmäßig feucht halten - Trockenheit lässt die Knospen abfallen; nach der Blüte weniger gießen. Für die Blütenbildung ab Herbst etwa 6 Wochen kühler stellen und kurze Tage (keine künstliche Beleuchtung abends). Im Sommer alle 2 Wochen schwach düngen. Umtopfen: nur alle 3 Jahre im Frühjahr, eine Nummer größer, lockere Epiphyten-Erde (keine schwere Blumenerde).",
        health_signs: "Knospenabwurf = Trockenheit, Standortwechsel oder Zugluft; weiche, glasige Glieder = Staunässe; rötlich verfärbte Glieder = zu viel direkte Sonne oder Nährstoffmangel; keine Blüten = zu wenig Dunkelphase.",
    },
    SpeciesCare {
        key: "orchid",
        toxicity: Toxicity::NonToxic,
        display_name: "Orchidee",
        botanical_name: "Phalaenopsis (Schmetterlingsorchidee)",
        aliases: &["Phalaenopsis", "Schmetterlingsorchidee", "Moth Orchid"],
        light: LightLevel::Indirect,
        watering_interval_days: 7,
        amount_ml: 200,
        summer_multiplier: 0.85,
        winter_multiplier: 1.3,
        fertilizer_interval_days: Some(14),
        water_quality: WaterQuality::Filtered,
        care_notes: "In Rinde oder Sphagnum, NICHT in normaler Blumenerde. Etwa wöchentlich mit lauwarmem Wasser gründlich durchspülen und gut abtropfen lassen; nie im Wasser stehen, aber auch nie ganz austrocknen. Keine Eiswürfel, kein enthärtetes/salzhaltiges Wasser. Alle 2 Wochen schwach düngen. Nach der Blüte den Blütenstiel über dem dritten Knoten schneiden. Umtopfen: alle 2-3 Jahre nach der Blüte in frische Rinde, sobald das alte Substrat verrottet und zu nass wird.",
        health_signs: "Welke, ledrige Blätter = Durst oder (häufiger) Wurzelfäule durch Staunässe; gelbe Blätter = zu viel direktes Licht; silbrig-graue, feste Wurzeln = gesund, braun-matschige = faul; keine Blüte = zu wenig Licht oder fehlende Nachtabsenkung.",
    },
    SpeciesCare {
        key: "boston-fern",
        toxicity: Toxicity::NonToxic,
        display_name: "Schwertfarn",
        botanical_name: "Nephrolepis exaltata",
        aliases: &["Nephrolepis", "Boston Fern", "Bostonfarn", "Schwertfarn"],
        light: LightLevel::Indirect,
        watering_interval_days: 3,
        amount_ml: 200,
        summer_multiplier: 0.8,
        winter_multiplier: 1.4,
        fertilizer_interval_days: Some(30),
        water_quality: WaterQuality::Filtered,
        care_notes: "Gleichmäßig feucht halten, nie ganz austrocknen; hohe Luftfeuchte, gerne regelmäßig mit weichem Wasser besprühen. Salzarmes/destilliertes Wasser - Salze verursachen braune Spitzen. Hell-indirekt, keine direkte Sonne. Im Sommer alle 4-6 Wochen schwach düngen, im Winter gar nicht. Umtopfen: alle 1-2 Jahre im Frühjahr, humose lockere Erde; dabei lässt sich der Horst teilen.",
        health_signs: "Braune, knusprige Fiederblättchen = trockene Luft oder Salzrückstände; graue, schlaffe Wedel = komplett ausgetrocknet; gelbe Wedel = Staunässe; Blattfall = zu dunkel oder Zugluft.",
    },
    SpeciesCare {
        key: "weeping-fig",
        toxicity: Toxicity::MildlyToxic,
        display_name: "Birkenfeige",
        botanical_name: "Ficus benjamina",
        aliases: &["Ficus benjamina", "Weeping Fig", "Trauerfeige"],
        light: LightLevel::Bright,
        watering_interval_days: 9,
        amount_ml: 350,
        summer_multiplier: 0.85,
        winter_multiplier: 1.8,
        fertilizer_interval_days: Some(30),
        water_quality: WaterQuality::Tap,
        care_notes: "Obere 2-5 cm Erde antrocknen lassen, dann gründlich gießen; im Winter nur mäßig feucht halten. Sehr hell, aber keine direkte Mittagssonne. Reagiert sehr empfindlich auf Standortwechsel, Zugluft und Kälte - möglichst nicht mehr umstellen. Blätter gelegentlich mit lauwarmem Wasser abwischen. Umtopfen: alle 2-3 Jahre im Frühjahr und nur wenn stark durchwurzelt, eine Größe größer.",
        health_signs: "Plötzlicher massiver Blattabwurf = Standortwechsel, Zugluft, Kälte oder unregelmäßiges Gießen; gelbe Blätter = zu nass; klebrige Blätter/Gespinste = Blattläuse oder Spinnmilben bei trockener Heizungsluft.",
    },
    SpeciesCare {
        key: "hoya",
        toxicity: Toxicity::NonToxic,
        display_name: "Wachsblume",
        botanical_name: "Hoya carnosa",
        aliases: &["Hoya", "Wachsblume", "Wax Plant", "Porzellanblume"],
        light: LightLevel::Bright,
        watering_interval_days: 12,
        amount_ml: 200,
        summer_multiplier: 0.75,
        winter_multiplier: 1.8,
        fertilizer_interval_days: Some(30),
        water_quality: WaterQuality::Tap,
        care_notes: "Erst gießen, wenn das Substrat fast durchgetrocknet ist - Trockenheit verträgt sie besser als Nässe. Hell mit etwas Morgen-/Abendsonne; blüht am besten, wenn sie leicht beengt steht. Den Blütenstand nach der Blüte NICHT entfernen, dort blüht sie wieder. Im Sommer schwach düngen. Umtopfen: nur alle 2-3 Jahre im Frühjahr, eine Nummer größer, sehr lockere Erde; danach 5-6 Wochen nicht düngen.",
        health_signs: "Runzelige, leicht weiche Blätter = Durst; gelbe, abfallende Blätter = Staunässe/Wurzelfäule; keine Blüten = zu wenig Licht; klebrige Blätter = Wollläuse oder Blattläuse.",
    },
    SpeciesCare {
        key: "african-violet",
        toxicity: Toxicity::NonToxic,
        display_name: "Usambaraveilchen",
        botanical_name: "Streptocarpus sect. Saintpaulia",
        aliases: &["Saintpaulia", "African Violet", "Veilchen"],
        light: LightLevel::Indirect,
        watering_interval_days: 6,
        amount_ml: 80,
        summer_multiplier: 0.9,
        winter_multiplier: 1.3,
        fertilizer_interval_days: Some(14),
        water_quality: WaterQuality::Filtered,
        care_notes: "Von UNTEN gießen (Untersetzer oder Docht): Wasser auf den behaarten Blättern gibt Flecken, Wasser in der Blattrosette verursacht Kronenfäule. Lauwarmes, weiches Wasser; gleichmäßig feucht, aber nie nass. Hell-indirekt, keine direkte Sonne (sonst bleiche Flecken). Sehr schwach, aber regelmäßig düngen. Umtopfen: alle 6-12 Monate in frische lockere Erde, die Krone muss über der Erde bleiben, Topf eher klein halten.",
        health_signs: "Gelbe, matschige Blätter = Überwässerung oder Kronenfäule; braune Flecken auf Blättern = kaltes Wasser oder Sonne auf nassen Blättern; blasse Blätter und keine Blüten = zu wenig Licht; weißer Salbrand am Topfrand = zu viel Dünger.",
    },
    SpeciesCare {
        key: "cast-iron-plant",
        toxicity: Toxicity::NonToxic,
        display_name: "Schusterpalme",
        botanical_name: "Aspidistra elatior",
        aliases: &["Aspidistra", "Cast Iron Plant", "Schusterpalme", "Metzgerpalme"],
        light: LightLevel::Low,
        watering_interval_days: 14,
        amount_ml: 250,
        summer_multiplier: 0.8,
        winter_multiplier: 1.8,
        fertilizer_interval_days: Some(90),
        water_quality: WaterQuality::Tap,
        care_notes: "Sehr robust: verträgt wenig Licht, trockene Heizungsluft und gelegentliches Vergessen. Gießen, wenn die oberen 2-3 cm trocken sind; im Winter sparsam. Keine direkte Sonne. Selten schwach düngen. Umtopfen: nur alle 4-5 Jahre im Frühjahr, eine Nummer größer - sie mag Wurzelstörungen überhaupt nicht; dabei den Horst teilen.",
        health_signs: "Braune Blattspitzen = trockene Luft, Salze oder zu viel Sonne; gelbe Blätter = Staunässe; blasse, ausgebleichte Blätter = zu hell; eingerollte Blätter = längere Trockenheit.",
    },
    SpeciesCare {
        key: "tradescantia",
        toxicity: Toxicity::MildlyToxic,
        display_name: "Dreimasterblume",
        botanical_name: "Tradescantia zebrina",
        aliases: &[
            "Tradescantia",
            "Zebrina",
            "Zebrakraut",
            "Zebrakraut Discolor",
            "Wandering Jew",
            "Inch Plant",
        ],
        light: LightLevel::Bright,
        watering_interval_days: 5,
        amount_ml: 150,
        summer_multiplier: 0.8,
        winter_multiplier: 1.5,
        fertilizer_interval_days: Some(30),
        water_quality: WaterQuality::Tap,
        care_notes: "Mäßig, aber regelmäßig gießen (oberer Zentimeter darf antrocknen), nicht komplett austrocknen lassen. Hell-indirekt - nur bei gutem Licht bleiben die Streifen kräftig. Triebe regelmäßig einkneifen, sonst vergeilt sie; Stecklinge bewurzeln sehr leicht in Wasser. Alle 4-6 Wochen schwach düngen. Umtopfen: alle 1-3 Jahre im Frühjahr, eine Größe größer; ältere kahle Pflanzen einfach aus Stecklingen neu ziehen.",
        health_signs: "Lange, kahle Triebe mit blassen Blättern = zu wenig Licht (vergeilt); knusprige Blattspitzen = zu trocken; braune, matschige Blätter = Staunässe; Verlust der Streifen = zu dunkel.",
    },
    SpeciesCare {
        key: "syngonium",
        toxicity: Toxicity::Toxic,
        display_name: "Purpurtute",
        botanical_name: "Syngonium podophyllum",
        aliases: &["Syngonium", "Arrowhead Plant", "Pfeilblatt", "Purpurtute"],
        light: LightLevel::Indirect,
        watering_interval_days: 7,
        amount_ml: 200,
        summer_multiplier: 0.85,
        winter_multiplier: 1.6,
        fertilizer_interval_days: Some(30),
        water_quality: WaterQuality::Tap,
        care_notes: "Obere 1-2 cm antrocknen lassen, gleichmäßig leicht feucht halten, hohe Luftfeuchte. Junge Blätter sind pfeilförmig, adulte gelappt - beides ist normal. Triebe einkneifen für buschigen Wuchs. Milchsaft mit Calciumoxalat ist für Haustiere und Kinder giftig. Alle 4-8 Wochen schwach düngen. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Nummer größer, lockere Erde; danach eine Woche sparsamer gießen.",
        health_signs: "Gelbe untere Blätter = Überwässerung; braune, knusprige Blattreander = trockene Luft oder Kälte; blasse, kleine Blätter = zu wenig Licht; hängende Blätter = Durst oder Wurzelfäule.",
    },
    SpeciesCare {
        key: "parlor-palm",
        toxicity: Toxicity::NonToxic,
        display_name: "Bergpalme",
        botanical_name: "Chamaedorea elegans",
        aliases: &["Chamaedorea", "Parlor Palm", "Zimmerpalme", "Bergpalme"],
        light: LightLevel::Low,
        watering_interval_days: 7,
        amount_ml: 250,
        summer_multiplier: 0.8,
        winter_multiplier: 1.6,
        fertilizer_interval_days: Some(30),
        water_quality: WaterQuality::Filtered,
        care_notes: "Gleichmäßig feucht, aber keine Staunässe: vor dem nächsten Gießen die Oberfläche antrocknen lassen und bis unten durchspülen (spült Salze aus). Weiches Wasser, gelegentlich die Wedel abduschen - das beugt Spinnmilben vor. Verträgt auch weniger Licht; für Haustiere ungiftig. Sparsam düngen. Umtopfen: alle 2-3 Jahre im Frühjahr, nur eine Nummer größer, lockere drainierende Erde und nicht zu tief setzen (Übertöpfen führt zu Wurzelfäule).",
        health_signs: "Braune Blattspitzen = Salze/Fluorid im Wasser, trockene Luft oder Zugluft; gelbe Wedel = zu nass oder Nährstoffmangel; feine Gespinste und gesprenkelte Blätter = Spinnmilben; braune untere Wedel = normal alternd.",
    },

    // --- 26-35 Sukkulenten (Pflichtkategorie) -----------------------------
    grow("echeveria", "Echeveria", "Echeveria elegans", &["Echeverie", "Rosettendickblatt", "Sukkulente", "Sukkulenten"], GrowthForm::Succulent)
        .with_light(LightLevel::Bright)
        .with_notes("Rosetten-Sukkulente: kein Wasser in der Rosette stehen lassen (Fäulnis), nur von unten gießen. Sehr hell, im Winter kühl und trocken. Kindel ('Kleine') lassen sich abtrennen. Umtopfen: alle 2 Jahre im Frühjahr in mineralische Kakteenerde, flacher Topf."),
    grow("haworthia", "Haworthia", "Haworthia fasciata", &["Zebra-Haworthie", "Zwergaloe", "Sukkulente"], GrowthForm::Succulent)
        .with_light(LightLevel::Indirect)
        .with_interval(18),
    grow("lithops", "Lebende Steine", "Lithops spp.", &["Lithops", "Hottentottenpopo", "Sukkulente"], GrowthForm::Succulent)
        .with_interval(21)
        .with_amount(60)
        .with_notes("Lebende Steine: extrem sparsam gießen. Während der Blattwechsel-Phase im Frühjahr und nach der Blüte gar nicht gießen, bis die alten Blätter trocken sind. Sehr hell, mineralisches Substrat, tiefer Topf für die Pfahlwurzel. Umtopfen: alle 3-4 Jahre nach der Blüte, nur eine Nummer größer."),
    grow("kalanchoe", "Kalanchoe", "Kalanchoe blossfeldiana", &["Flammendes Käthchen", "Kalanchoe", "Sukkulente"], GrowthForm::Succulent).with_toxicity(Toxicity::Toxic)
        .with_factors(0.8, 1.5)
        .with_fert(Some(30))
        .with_light(LightLevel::Bright),
    grow("sedum", "Fetthenne", "Sedum morganianum", &["Sedum", "Eselsschwanz", "Mauerpfeffer", "Sukkulente"], GrowthForm::Succulent)
        .with_amount(100),
    grow("sempervivum", "Hauswurz", "Sempervivum tectorum", &["Dachwurz", "Sempervivum", "Sukkulente"], GrowthForm::Succulent)
        .with_interval(18)
        .with_light(LightLevel::Direct),
    grow("gasteria", "Gasteria", "Gasteria verrucosa", &["Ochsenzunge", "Sukkulente"], GrowthForm::Succulent)
        .with_light(LightLevel::Indirect)
        .with_interval(18),
    grow("portulacaria", "Elefantenbusch", "Portulacaria afra", &["Portulacaria", "Geldbaum-Verwandter", "Sukkulente"], GrowthForm::Succulent)
        .with_interval(12)
        .with_amount(150),
    grow("sternwurz", "Sternwurz", "Orostachys iwarenge", &["Orostachys", "Chinesische Narrenkappe", "Chinesischer Mauerpfeffer", "Sukkulente", "Sternwurz"], GrowthForm::Succulent)
        .with_interval(14)
        .with_notes("Sternwurz = Orostachys (Dickblattgewächs), eine sukkulente Rosettenpflanze aus Ostasien. Sehr hell, kühl und trocken überwintern; im Sommer mäßig gießen. Monokarp: die Rosette blüht einmal, stirbt danach ab, bildet aber reichlich Kindel. Umtopfen: alle 2-3 Jahre im Frühjahr in mineralisches Substrat; Kindel abtrennen und neu bewurzeln. Hinweis: historisch bezeichnet 'Sternwurz' auch die Bergaster (Aster amellus), die ebenfalls im Katalog steht."),
    grow("graptopetalum", "Geisterpflanze", "Graptopetalum paraguayense", &["Graptopetalum", "Sukkulente"], GrowthForm::Succulent)
        .with_light(LightLevel::Bright),

    // --- 36-40 Karnivoren --------------------------------------------------
    grow("venus-flytrap", "Venusfliegenfalle", "Dionaea muscipula", &["Dionaea", "Venus Flytrap", "Fleischfressende Pflanze"], GrowthForm::Carnivorous)
        .with_notes("NUR destilliertes Wasser/Regenwasser/Umkehrosmose - Leitungswasser tötet sie (NC State, RHS, Iowa State). Topf im Sommer in 1-2 cm Wasser stellen, nie austrocknen lassen. Nährstoffarmes Substrat, NIEMALS düngen, Fallen nicht zum Spaß zufüttern/auslösen. Vollsonnig. Winterruhe: 3-4 Monate kühl (5-10 C), weniger Wasser, natürlich kürzere Tage. Umtopfen: alle 2-3 Jahre im zeitigen Frühjahr in frisches Torf/Kokos-Quarzsand-Gemisch, keine Blumenerde.")
        .with_signs("Schwarze Fallen = natürliche Alterung, zu trockene Luft oder Mineralien im Wasser; keine neuen Fallen = fehlende Winterruhe oder zu wenig Licht; bleiche Rosette = Leitungswasser/Härte; weiche schwarze Stellen = Staunässe; keine Fallenbewegung = Pflanze in der Winterruhe oder geschwächt."),
    grow("nepenthes", "Kannenpflanze", "Nepenthes x hybrida", &["Nepenthes", "Karnivore"], GrowthForm::Carnivorous)
        .with_interval(4)
        .with_light(LightLevel::Bright),
    grow("drosera", "Sonnentau", "Drosera capensis", &["Drosera", "Karnivore", "Taublatt"], GrowthForm::Carnivorous),
    grow("sarracenia", "Schlauchpflanze", "Sarracenia leucophylla", &["Sarracenia", "Karnivore", "Trompetenpflanze"], GrowthForm::Carnivorous)
        .with_interval(2),
    grow("pinguicula", "Fettkraut", "Pinguicula vulgaris", &["Pinguicula", "Karnivore", "Butterkraut"], GrowthForm::Carnivorous),

    // --- 41-48 Zitrus ------------------------------------------------------
    grow("calamondin", "Calamondin", "x Citrofortunella microcarpa", &["Calamondinorange", "Zwergorange", "Citrus mitis", "Calamondin"], GrowthForm::Citrus).with_toxicity(Toxicity::MildlyToxic)
        .with_notes("Calamondin (Texas A&M, RHS): sehr hell, im Sommer draußen, im Winter kühl (5-10 C) und hell überwintern; vor dem Umzug eine Woche langsam akklimatisieren (sonst Blattabwurf). Obere 2 cm Erde antrocknen lassen, dann gründlich gießen, keine Staunässe - Staunässe tötet Zitrus. Weiches Wasser (salzempfindlich). März-September alle 1-2 Wochen Zitrusdünger, im Winter halbe Dosis oder pausieren. Kleine saure Früchte, ganz essbar. Umtopfen: alle 3-4 Jahre im Frühjahr, nur eine Nummer größer, Zitruserde, Wurzelhals nicht tiefer setzen."),
    grow("zitrone", "Zitrone", "Citrus limon", &["Zitronenbaum", "Citrus limon"], GrowthForm::Citrus).with_toxicity(Toxicity::MildlyToxic),
    grow("limette", "Limette", "Citrus aurantiifolia", &["Lime", "Citrus aurantiifolia"], GrowthForm::Citrus).with_toxicity(Toxicity::MildlyToxic),
    grow("orange", "Orange", "Citrus sinensis", &["Apfelsine", "Orangenbaum"], GrowthForm::Citrus).with_toxicity(Toxicity::MildlyToxic),
    grow("mandarine", "Mandarine", "Citrus reticulata", &["Clementine", "Mandarinenbaum", "Satsuma"], GrowthForm::Citrus).with_toxicity(Toxicity::MildlyToxic),
    grow("kumquat", "Kumquat", "Fortunella japonica", &["Zwergorange", "Fortunella", "Kumquatbaum"], GrowthForm::Citrus).with_toxicity(Toxicity::MildlyToxic),
    grow("grapefruit", "Grapefruit", "Citrus paradisi", &["Pampelmuse", "Citrus paradisi"], GrowthForm::Citrus).with_toxicity(Toxicity::MildlyToxic),
    grow("pomeranze", "Pomeranze", "Citrus aurantium", &["Bitterorange", "Sevilla-Orange", "Citrus aurantium"], GrowthForm::Citrus).with_toxicity(Toxicity::MildlyToxic),

    // --- 49-60 Kräuter ----------------------------------------------------
    grow("basilikum", "Basilikum", "Ocimum basilicum", &["Basil", "Basilienkraut", "Königskraut", "Basilikum"], GrowthForm::Herb)
        .with_notes("Basilikum: warm (>15 C), sonnig, windgeschützt, gleichmäßig feucht aber keine Staunässe - nie von oben auf die Blätter gießen (Pilzkrankheiten). Regelmäßig Triebspitzen über dem Blattpaar schneiden, sonst schießt es in die Blüte und wird bitter. Alle 2 Wochen schwach düngen. Einjährig. Umtopfen: nach dem Kauf in einen größeren Topf mit lockere Kräutererde, eine Nummer größer; mehrfach im Jahr neu aussäen."),
    grow("minze", "Minze", "Mentha x piperita", &["Pfefferminze", "Mentha", "Nana-Minze", "Minze"], GrowthForm::Herb).with_toxicity(Toxicity::MildlyToxic)
        .with_notes("Minze ist sehr durstig und verträgt keine Trockenheit; gleichmäßig feucht, aber keine Staunässe. Bildet unterirdische Ausläufer und wuchert stark - deshalb immer im eigenen Topf halten, im Garten in eine Wurzelsperre. Hell bis halbschattig. Alle 2-3 Wochen schwach düngen, regelmäßig ernten. Umtopfen: jährlich im Frühjahr teilen, eine Nummer größer, nahrhafte lockere Erde; im Winter zieht sie ein und treibt neu aus."),
    grow("petersilie", "Petersilie", "Petroselinum crispum", &["Petersil", "Petroselinum"], GrowthForm::Herb).with_toxicity(Toxicity::MildlyToxic)
        .with_interval(4),
    grow("schnittlauch", "Schnittlauch", "Allium schoenoprasum", &["Chives", "Allium schoenoprasum"], GrowthForm::Herb).with_toxicity(Toxicity::Toxic)
        .with_interval(4),
    grow("dill", "Dill", "Anethum graveolens", &["Dillkraut", "Anethum"], GrowthForm::Herb)
        .with_interval(4),
    grow("koriander", "Koriander", "Coriandrum sativum", &["Cilantro", "Wanzenkraut", "Coriandrum"], GrowthForm::Herb)
        .with_interval(4),
    grow("thymian", "Thymian", "Thymus vulgaris", &["Quendel", "Thymus", "Gartenthymian"], GrowthForm::Herb)
        .with_interval(7)
        .with_water(WaterQuality::Tap),
    grow("rosmarin", "Rosmarin", "Salvia rosmarinus", &["Rosmarinus officinalis", "Rosmarin"], GrowthForm::Herb)
        .with_interval(7)
        .with_light(LightLevel::Direct),
    grow("salbei", "Salbei", "Salvia officinalis", &["Gartensalbei", "Salvia"], GrowthForm::Herb)
        .with_interval(7),
    grow("oregano", "Oregano", "Origanum vulgare", &["Dost", "Wilder Majoran", "Origanum"], GrowthForm::Herb).with_toxicity(Toxicity::MildlyToxic)
        .with_interval(7),
    grow("zitronenmelisse", "Zitronenmelisse", "Melissa officinalis", &["Melisse", "Melissa"], GrowthForm::Herb),
    grow("majoran", "Majoran", "Origanum majorana", &["Wurstkraut", "Origanum majorana"], GrowthForm::Herb).with_toxicity(Toxicity::MildlyToxic)
        .with_interval(7),

    // --- 61-72 Gemüse, Zwiebeln, Bulben ------------------------------------
    grow("speisezwiebel", "Speisezwiebel", "Allium cepa", &["Zwiebel", "Küchenzwiebel", "Sommerzwiebel", "Speisezwiebel"], GrowthForm::Bulb).with_toxicity(Toxicity::Toxic)
        .with_notes("Speisezwiebel: sonnig, lockere sandige Erde, mäßig gießen - Staunässe lässt die Zwiebel faulen. Sobald sich die Blätter gelb legen und umknicken, Gießen komplett einstellen, Zwiebeln ernten und trocken/kühl lagern (Curieren). Alle 2-3 Wochen schwach düngen, gegen Ende nicht mehr. Umtopfen: Steckzwiebeln/Samen im Frühjahr direkt in den Endtopf, flach setzen (Spitze knapp über der Erde), eine Nummer größer; keine tiefen Gefäße."),
    grow("knoblauch", "Knoblauch", "Allium sativum", &["Knoblauchzehe", "Allium sativum"], GrowthForm::Bulb).with_toxicity(Toxicity::Toxic),
    grow("lauch", "Lauch", "Allium porrum", &["Porree", "Allium porrum"], GrowthForm::Bulb).with_toxicity(Toxicity::Toxic)
        .with_interval(5),
    grow("schalotte", "Schalotte", "Allium cepa var. aggregatum", &["Eschlauch", "Schalottenzwiebel"], GrowthForm::Bulb).with_toxicity(Toxicity::Toxic),
    grow("fruehlingszwiebel", "Fruehlingszwiebel", "Allium fistulosum", &["Lauchzwiebel", "Frühlingslauch", "Allium fistulosum"], GrowthForm::Bulb).with_toxicity(Toxicity::Toxic)
        .with_interval(4),
    grow("tomate", "Tomate", "Solanum lycopersicum", &["Tomatenpflanze", "Paradeiser", "Solanum"], GrowthForm::Vegetable).with_toxicity(Toxicity::MildlyToxic),
    grow("paprika", "Paprika", "Capsicum annuum", &["Peperoni", "Gemüsepaprika", "Capsicum"], GrowthForm::Vegetable),
    grow("gurke", "Gurke", "Cucumis sativus", &["Salatgurke", "Cucumis"], GrowthForm::Vegetable)
        .with_interval(3),
    grow("zucchini", "Zucchini", "Cucurbita pepo", &["Courgette", "Cucurbita"], GrowthForm::Vegetable)
        .with_interval(3),
    grow("karotte", "Karotte", "Daucus carota", &["Möhre", "Wurzel", "Daucus"], GrowthForm::Vegetable)
        .with_amount(200),
    grow("radieschen", "Radieschen", "Raphanus sativus", &["Radies", "Raphanus"], GrowthForm::Vegetable)
        .with_interval(3),
    grow("salat", "Salat", "Lactuca sativa", &["Kopfsalat", "Pflücksalat", "Lactuca"], GrowthForm::Vegetable)
        .with_interval(2)
        .with_light(LightLevel::Bright),

    // --- 73-80 Begonien und Blühpflanzen ---------------------------------
    grow("begonia", "Begonie", "Begonia rex", &["Blattbegonie", "Königsbegonie", "Rex-Begonie", "Begonia"], GrowthForm::Flowering).with_toxicity(Toxicity::Toxic)
        .with_notes("Begonien: hell-indirekt, gleichmäßig leicht feucht, aber empfindlich gegen Staunässe und kaltes Wasser auf den Blättern (Flecken, Mehltau). Rhizom-/Blattbegonien nicht zu tief setzen, lieber von unten gießen. Im Winter weniger gießen und nicht düngen. Alle 2 Wochen schwach düngen. Umtopfen: alle 1-2 Jahre im Frühjahr in lockere, humose Erde, eher flacher Topf; Rhizome horizontal auf die Erde setzen."),
    grow("knollenbegonie", "Knollenbegonie", "Begonia x tuberhybrida", &["Begonia tuberhybrida", "Knollenbegonie"], GrowthForm::Flowering).with_toxicity(Toxicity::Toxic)
        .with_water(WaterQuality::Filtered),
    grow("alpenveilchen", "Alpenveilchen", "Cyclamen persicum", &["Cyclamen", "Zyklame", "Alpenveilchen"], GrowthForm::Flowering).with_toxicity(Toxicity::Toxic)
        .with_water(WaterQuality::Filtered),
    grow("streptocarpus", "Drehfrucht", "Streptocarpus x hybridus", &["Streptocarpus", "Kapveilchen"], GrowthForm::Flowering)
        .with_water(WaterQuality::Filtered),
    grow("primel", "Primel", "Primula vulgaris", &["Schlüsselblume", "Primula", "Primel"], GrowthForm::Flowering).with_toxicity(Toxicity::MildlyToxic),
    grow("weihnachtsstern", "Weihnachtsstern", "Euphorbia pulcherrima", &["Poinsettie", "Adventstern", "Euphorbia"], GrowthForm::Flowering).with_toxicity(Toxicity::MildlyToxic)
        .with_notes("Weihnachtsstern: hell-indirekt, mäßig gießen, keine Staunässe, nicht unter 15 C und keine Zugluft. Für die Rotfärbung ab September ca. 6 Wochen 12-14 Stunden ununterbrochene Dunkelheit pro Tag (Kurztag). Milchsaft reizt Haut und Schleimhäute. Umtopfen: alle 1-2 Jahre nach der Blüte im Frühjahr, eine Nummer größer, lockere Erde; nach dem Umtopfen 2-3 Wochen nicht düngen."),
    grow("amaryllis", "Amaryllis", "Hippeastrum x hybridum", &["Ritterstern", "Hippeastrum"], GrowthForm::Flowering).with_toxicity(Toxicity::Toxic)
        .with_amount(200),
    grow("bergaster", "Bergaster", "Aster amellus", &["Sternwurz", "Kalkaster", "Aster"], GrowthForm::Flowering)
        .with_notes("Sternwurz (DWDS) bezeichnet historisch auch die Bergaster (Aster amellus) - eine mehrjährige, winterharte Gartenstaude mit blauen Sternchenblüten im Spätsommer. Sonnig, kalkhaltiger durchlässiger Boden, mäßig gießen, im Frühjahr zurückschneiden. Umtopfen: alle 2-3 Jahre im Frühjahr teilen, eine Nummer größer; Staude alle 3-4 Jahre verjüngen, sonst blüht sie weniger."),

    // --- 81-85 Farne -------------------------------------------------------
    grow("frauenhaarfarn", "Frauenhaarfarn", "Adiantum capillus-veneris", &["Adiantum", "Venushaarfarn", "Frauenhaar"], GrowthForm::Fern),
    grow("saumfarn", "Saumfarn", "Pteris cretica", &["Pteris", "Streifenfarn", "Saumfarn"], GrowthForm::Fern),
    grow("geweihfarn", "Geweihfarn", "Platycerium bifurcatum", &["Platycerium", "Hirschgeweihfarn", "Geweihfarn"], GrowthForm::Fern)
        .with_interval(5),
    grow("nestfarn", "Nestfarn", "Asplenium nidus", &["Asplenium", "Vogelnestfarn", "Nestfarn"], GrowthForm::Fern),
    grow("davallia", "Hasenpfotenfarn", "Davallia fejeensis", &["Davallia", "Kaninchenpfötchenfarn"], GrowthForm::Fern)
        .with_interval(5),

    // --- 86-95 Aroiden und Blattpflanzen -----------------------------------
    grow("philodendron", "Philodendron", "Philodendron hederaceum", &["Baumfreund", "Herzblatt-Philodendron", "Philodendron"], GrowthForm::Aroid).with_toxicity(Toxicity::Toxic),
    grow("dieffenbachie", "Dieffenbachie", "Dieffenbachia seguine", &["Dieffenbachia", "Schweigrohr", "Dieffenbachie"], GrowthForm::Aroid).with_toxicity(Toxicity::Toxic)
        .with_notes("Dieffenbachie: hell-indirekt, gleichmäßig leicht feucht, im Winter seltener. Alle 4 Wochen schwach düngen. Blätter gelegentlich abwischen. Der Milchsaft enthält Calciumoxalat und ist stark reizend/giftig - Handschuhe beim Schneiden, von Kindern und Haustieren fernhalten. Umtopfen: alle 2 Jahre im Frühjahr, eine Größe größer, lockere Erde; nach dem Umtopfen eine Woche sparsam gießen."),
    grow("alocasia", "Alocasia", "Alocasia amazonica", &["Elefantenohr", "Pfeilblatt", "Alocasia"], GrowthForm::Aroid).with_toxicity(Toxicity::Toxic)
        .with_amount(300),
    grow("aglaonema", "Kolbenfaden", "Aglaonema modestum", &["Aglaonema", "Zimmergrün", "Kolbenfaden"], GrowthForm::Foliage).with_toxicity(Toxicity::Toxic)
        .with_interval(9),
    grow("anthurium", "Flamingoblume", "Anthurium andraeanum", &["Anthurium", "Schweifblume", "Flamingoblume"], GrowthForm::Aroid).with_toxicity(Toxicity::Toxic)
        .with_water(WaterQuality::Filtered),
    grow("caladium", "Buntwurz", "Caladium bicolor", &["Caladium", "Engelsflügel", "Buntwurz"], GrowthForm::Foliage).with_toxicity(Toxicity::Toxic)
        .with_interval(5),
    grow("fittonia", "Mosaikpflanze", "Fittonia albivenis", &["Fittonia", "Nervenpflanze", "Mosaikpflanze"], GrowthForm::Foliage)
        .with_interval(4)
        .with_water(WaterQuality::Filtered),
    grow("peperomia", "Zwergpfeffer", "Peperomia obtusifolia", &["Peperomia", "Peperomie", "Zwergpfeffer"], GrowthForm::Foliage)
        .with_interval(10)
        .with_amount(120),
    grow("strelitzia", "Paradiesvogelblume", "Strelitzia nicolai", &["Strelitzie", "Weiße Paradiesvogelblume", "Strelitzia"], GrowthForm::Foliage).with_toxicity(Toxicity::Toxic)
        .with_interval(9)
        .with_amount(500)
        .with_light(LightLevel::Bright),
    grow("kroton", "Kroton", "Codiaeum variegatum", &["Wunderstrauch", "Codiaeum", "Kroton"], GrowthForm::Woody).with_toxicity(Toxicity::Toxic)
        .with_interval(7)
        .with_light(LightLevel::Bright),

    // --- 96-100 Gehölze und Sonstige --------------------------------------
    grow("yucca", "Yucca", "Yucca elephantipes", &["Palmlilie", "Riesenpalmlilie", "Yucca"], GrowthForm::Woody).with_toxicity(Toxicity::MildlyToxic)
        .with_interval(14)
        .with_amount(250)
        .with_light(LightLevel::Direct),
    grow("cordyline", "Keulenlilie", "Cordyline fruticosa", &["Cordyline", "Ti-Pflanze", "Keulenlilie"], GrowthForm::Woody).with_toxicity(Toxicity::MildlyToxic)
        .with_water(WaterQuality::Filtered),
    grow("schefflera", "Strahlenaralie", "Schefflera arboricola", &["Schefflera", "Zimmeraralie", "Strahlenaralie"], GrowthForm::Woody).with_toxicity(Toxicity::MildlyToxic),
    grow("zimmertanne", "Zimmertanne", "Araucaria heterophylla", &["Araucaria", "Norfolktanne", "Zimmertanne"], GrowthForm::Woody)
        .with_light(LightLevel::Indirect),
    grow("hibiskus", "Roseneibisch", "Hibiscus rosa-sinensis", &["Hibiscus", "Chinaröschen", "Roseneibisch"], GrowthForm::Woody)
        .with_interval(4)
        .with_fert(Some(14))
        .with_light(LightLevel::Direct),

    // --- 102-201: 100 weitere verbreitete Arten (Wachstumsform-Defaults, Quellen in docs/PLANT_CARE_RESEARCH.md) ---
    grow("monstera-adansonii", "Affenmaske", "Monstera adansonii", &["Swiss Cheese Vine", "Monstera obliqua", "Affenmaske"], GrowthForm::Aroid)
        .with_interval(7)
        .with_amount(250)
        .with_factors(0.9, 1.9)
        .with_fert(Some(21))
        .with_notes("Hell-indirekt, keine pralle Mittagssonne. Obere 2 cm Erde antrocknen lassen, dann gründlich gießen; Staunässe vermeiden. Hohe Luftfeuchte und eine Kletterhilfe oder Moosstab geben Halt, Blätter regelmäßig abwischen. Im Winter seltener gießen. Alle 2-3 Wochen schwach düngen. Milchsaft mit Calciumoxalat ist für Haustiere und Kinder giftig. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Nummer größer, lockere drainierende Erde.")
        .with_signs("Gelbe Blätter bei nasser Erde = Überwässerung; braune Blattränder = trockene Luft; kleine Blätter ohne Löcher = zu wenig Licht; schwarze weiche Stiele = Wurzelfäule.")
        .with_toxicity(Toxicity::Toxic),
    grow("philodendron-birkin", "Birkin-Philodendron", "Philodendron 'Birkin'", &["Philodendron Birkin", "Birkin-Philodendron"], GrowthForm::Aroid)
        .with_interval(8)
        .with_amount(250)
        .with_factors(0.85, 1.8)
        .with_fert(Some(30))
        .with_notes("Hell-indirekt bis hell; die cremeweißen Streifen brauchen gutes Licht, aber keine direkte Mittagssonne. Obere 2-3 cm antrocknen lassen, dann gründlich gießen, keine Staunässe. Blätter abwischen, hohe Luftfeuchte. Im Winter weniger gießen und nicht düngen. Alle 3-4 Wochen schwach düngen. Milchsaft ist giftig für Haustiere und Kinder. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Nummer größer, lockere Erde.")
        .with_signs("Gelbe Blätter = zu nass; braune Ränder = trockene Luft; grüne Blätter ohne Streifen = zu wenig Licht; schwarze weiche Stiele = Wurzelfäule.")
        .with_toxicity(Toxicity::Toxic),
    grow("philodendron-gloriosum", "Samt-Philodendron", "Philodendron gloriosum", &["Philodendron gloriosum", "Velvet Philodendron"], GrowthForm::Aroid)
        .with_light(LightLevel::Indirect)
        .with_interval(8)
        .with_amount(250)
        .with_factors(0.9, 1.7)
        .with_fert(Some(30))
        .with_water(WaterQuality::Tap)
        .with_notes("Hell-indirekt, keine direkte Mittagssonne. Die kriechende Art wächst über den Boden: breiter, flacher Topf, Rhizom nicht mit Erde bedecken. Obere 2 cm antrocknen lassen, dann gründlich gießen, hohe Luftfeuchte, keine Staunässe. Im Winter seltener. Alle 3-4 Wochen schwach düngen. Milchsaft giftig für Haustiere/Kinder. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Nummer größer, lockere Erde mit Rinde und Perlite.")
        .with_signs("Gelbe Blätter bei nasser Erde = Überwässerung; braune Ränder = trockene Luft; kleine Blätter = zu wenig Licht; schwarze weiche Stiele = Wurzelfäule.")
        .with_toxicity(Toxicity::Toxic),

    grow("philodendron-micans", "Samt-Philodendron", "Philodendron hederaceum var. micans", &["Philodendron micans", "Velvet Philodendron", "Samtblättriger Philodendron"], GrowthForm::Aroid)
        .with_light(LightLevel::Indirect)
        .with_interval(8)
        .with_amount(220)
        .with_factors(0.85, 1.9)
        .with_fert(Some(30))
        .with_water(WaterQuality::Tap)
        .with_notes("Hell-indirekt, vor direkter Mittagssonne schützen. Samtige Herzblätter, kletternd oder hängend; obere 2-3 cm antrocknen lassen, dann gründlich gießen, keine Staunässe. Hohe Luftfeuchte, Blätter nicht nass abwischen. Im Winter deutlich seltener. Alle 4 Wochen schwach düngen. Milchsaft giftig für Haustiere/Kinder. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Nummer größer, lockere drainierende Erde mit Moosstab.")
        .with_signs("Gelbe Blätter = zu nass; braune Ränder = trockene Luft; blasse Blätter = zu viel Sonne; schwarze weiche Stiele = Wurzelfäule.")
        .with_toxicity(Toxicity::Toxic),

    grow("alocasia-zebrina", "Zebra-Alocasia", "Alocasia zebrina", &["Alocasia zebrina", "Zebra Elephant Ear"], GrowthForm::Aroid)
        .with_interval(5)
        .with_amount(250)
        .with_factors(0.85, 2.0)
        .with_fert(Some(21))
        .with_water(WaterQuality::Filtered)
        .with_notes("Hell-indirekt, hohe Luftfeuchte; obere 2 cm antrocknen lassen, gleichmäßig leicht feucht, keine Staunässe. Im Winter bei kühleren Temperaturen weniger gießen (Ruhephase). Weiches Wasser verwenden. Alle 2-3 Wochen schwach düngen. Milchsaft giftig für Haustiere/Kinder. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Nummer größer, grobe drainierende Erde.")
        .with_signs("Gelbe Blätter = Staunässe; braune Ränder = trockene Luft; welke Blätter = Durst oder Wurzelfäule; Blattabwurf im Winter = normale Ruhephase.")
        .with_toxicity(Toxicity::Toxic),
    grow("alocasia-black-velvet", "Schwarzsamt-Alocasia", "Alocasia reginula 'Black Velvet'", &["Alocasia Black Velvet", "Alocasia reginula"], GrowthForm::Aroid)
        .with_light(LightLevel::Indirect)
        .with_interval(7)
        .with_amount(150)
        .with_factors(0.9, 2.0)
        .with_fert(Some(30))
        .with_water(WaterQuality::Filtered)
        .with_notes("Hell-indirekt, keine direkte Sonne. Kompakte Juwel-Alocasia: luftige, drainierende Erde (Rinde, Perlite, Kokos), obere 2-3 cm antrocknen lassen, dann gründlich gießen; keine Staunässe. Hohe Luftfeuchte, weiches Wasser. Im Winter kühler und deutlich trockener (Ruhephase). Alle 3-4 Wochen schwach düngen. Milchsaft giftig. Umtopfen: alle 1-2 Jahre im Frühjahr, kleine Nummer größer, sehr luftige Erde.")
        .with_signs("Gelbe Blätter = Staunässe; braune Ränder = trockene Luft; welke Blätter = Durst oder Wurzelfäule; Blattabwurf im Winter = normale Ruhephase.")
        .with_toxicity(Toxicity::Toxic),

    grow("anthurium-clarinervium", "Samtanthurium", "Anthurium clarinervium", &["Anthurium clarinervium", "Velvet Anthurium"], GrowthForm::Aroid)
        .with_light(LightLevel::Indirect)
        .with_interval(7)
        .with_amount(180)
        .with_factors(0.9, 1.8)
        .with_fert(Some(30))
        .with_water(WaterQuality::Filtered)
        .with_notes("Hell-indirekt, keine direkte Sonne. Epiphytisches Samtanthurium: sehr luftige Erde mit Rinde, Perlite und wenig Torf, obere 2-3 cm antrocknen lassen, dann gründlich gießen; keine Staunässe. Hohe Luftfeuchte über 60 %, weiches Wasser. Im Winter seltener gießen. Alle 4-6 Wochen schwach düngen. Milchsaft giftig. Umtopfen: alle 1-2 Jahre im Frühjahr, nur eine Nummer größer, luftige Orchideen-/Aroidenerde.")
        .with_signs("Gelbe Blätter = zu nass; braune Ränder = trockene Luft; welke Blätter = Durst oder Wurzelfäule; neue Blätter ohne Muster = zu wenig Licht.")
        .with_toxicity(Toxicity::Toxic),

    grow("anthurium-crystallinum", "Kristall-Anthurium", "Anthurium crystallinum", &["Anthurium crystallinum", "Crystal Anthurium"], GrowthForm::Aroid)
        .with_interval(7)
        .with_amount(200)
        .with_factors(0.9, 1.8)
        .with_fert(Some(30))
        .with_water(WaterQuality::Filtered)
        .with_toxicity(Toxicity::Toxic),
    grow("epipremnum-pinnatum", "Gefiedertes Fensterblatt", "Epipremnum pinnatum", &["Dragon Tail Plant", "Epipremnum pinnatum", "Gefiedertes Fensterblatt"], GrowthForm::Aroid)
        .with_light(LightLevel::Indirect)
        .with_interval(7)
        .with_amount(250)
        .with_factors(0.85, 1.8)
        .with_fert(Some(30))
        .with_water(WaterQuality::Tap)
        .with_notes("Hell-indirekt, kletternde Art mit Moosstab; gute Lichtmenge fördert größere, gefiederte Blätter. Obere 2 cm antrocknen lassen, dann gründlich gießen, keine Staunässe. Luftfeuchte normal bis hoch, Blätter abwischen. Im Winter seltener. Alle 4 Wochen schwach düngen. Milchsaft giftig für Haustiere/Kinder. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Nummer größer, lockere drainierende Erde.")
        .with_signs("Gelbe Blätter = zu nass; kleine ungeteilte Blätter = zu wenig Licht; braune Ränder = trockene Luft; schwarze weiche Stiele = Wurzelfäule.")
        .with_toxicity(Toxicity::Toxic),

    grow("scindapsus-pictus", "Silber-Pothos", "Scindapsus pictus", &["Satin Pothos", "Silver Pothos", "Scindapsus pictus"], GrowthForm::Aroid)
        .with_light(LightLevel::Indirect)
        .with_interval(8)
        .with_amount(200)
        .with_factors(0.85, 1.9)
        .with_fert(Some(30))
        .with_water(WaterQuality::Tap)
        .with_notes("Hell-indirekt bis halbschattig, keine direkte Mittagssonne. Kletternde oder hängende Art mit silbrigen Flecken; obere 2-3 cm antrocknen lassen, dann gründlich gießen, keine Staunässe. Verträgt normale Luftfeuchte. Im Winter deutlich seltener gießen. Alle 4-6 Wochen schwach düngen. Milchsaft giftig für Haustiere/Kinder. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Nummer größer, lockere drainierende Erde; Kletterhilfe geben.")
        .with_signs("Gelbe Blätter bei nasser Erde = Überwässerung; eingerollte Blätter = Durst; blasse Blätter = zu wenig Licht; schwarze weiche Stiele = Wurzelfäule.")
        .with_toxicity(Toxicity::Toxic),

    grow("rhaphidophora-tetrasperma", "Mini-Monstera", "Rhaphidophora tetrasperma", &["Mini Monstera", "Monstera minima", "Rhaphidophora tetrasperma"], GrowthForm::Aroid)
        .with_light(LightLevel::Indirect)
        .with_interval(7)
        .with_amount(250)
        .with_factors(0.9, 1.8)
        .with_fert(Some(21))
        .with_water(WaterQuality::Tap)
        .with_notes("Hell-indirekt, gute Lichtmenge fördert die charakteristischen Einschnitte. Schnell kletternde Art: Moosstab geben, obere 2 cm antrocknen lassen, dann gründlich gießen, keine Staunässe. Hohe Luftfeuchte, Blätter abwischen. Im Winter seltener. Alle 2-3 Wochen schwach düngen. Milchsaft giftig für Haustiere/Kinder. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Nummer größer, lockere drainierende Erde.")
        .with_signs("Gelbe Blätter = zu nass; ungeteilte Blätter = zu wenig Licht; braune Ränder = trockene Luft; schwarze weiche Stiele = Wurzelfäule.")
        .with_toxicity(Toxicity::Toxic),

    grow("zantedeschia-aethiopica", "Zimmercalla", "Zantedeschia aethiopica", &["Calla-Lilie", "Calla Lily", "Zantedeschia aethiopica"], GrowthForm::Aroid)
        .with_interval(5)
        .with_amount(250)
        .with_factors(0.9, 1.5)
        .with_fert(Some(21))
        .with_toxicity(Toxicity::Toxic),
    grow("colocasia-esculenta", "Taro", "Colocasia esculenta", &["Wasserbrotwurzel", "Taro", "Elephant Ear", "Colocasia esculenta"], GrowthForm::Aroid)
        .with_light(LightLevel::Bright)
        .with_interval(3)
        .with_amount(300)
        .with_factors(0.9, 2.0)
        .with_fert(Some(14))
        .with_toxicity(Toxicity::Toxic),
    grow("calathea-medallion", "Medaillon-Korbmarante", "Goeppertia roseopicta 'Medallion'", &["Calathea Medallion", "Calathea roseopicta", "Medaillon-Korbmarante"], GrowthForm::Foliage)
        .with_interval(6)
        .with_amount(220)
        .with_factors(0.8, 1.5)
        .with_fert(Some(30))
        .with_water(WaterQuality::Distilled)
        .with_notes("Nur destilliertes Wasser oder Regenwasser (Fluorid/Salze -> braune Ränder). Hell-indirekt, hohe Luftfeuchte über 60 %, gleichmäßig feucht ohne Staunässe. Blätter abends zusammengerollt = normal. Alle 4 Wochen schwach düngen. Umtopfen: alle 1-2 Jahre im Frühjahr, lockere humose Erde, eher flacher Topf.")
        .with_signs("Braune, knusprige Blattränder = trockene Luft oder Leitungswasser; eingerollte Blätter = Durst/Hitze; gelbe Blätter = Staunässe; blasse Blätter = zu wenig Licht."),
    grow("calathea-lancifolia", "Lanzen-Korbmarante", "Goeppertia lancifolia", &["Calathea lancifolia", "Rattlesnake Plant", "Lanzen-Korbmarante"], GrowthForm::Foliage)
        .with_light(LightLevel::Indirect)
        .with_interval(6)
        .with_amount(200)
        .with_factors(0.8, 1.5)
        .with_fert(Some(30))
        .with_water(WaterQuality::Distilled)
        .with_notes("Nur destilliertes Wasser oder Regenwasser (Fluorid/Salze -> braune Blätter). Hell-indirekt, hohe Luftfeuchte über 60 %, gleichmäßig feucht ohne Staunässe. Blätter abends eingerollt = normal. Alle 4 Wochen schwach düngen. Umtopfen: alle 1-2 Jahre im Frühjahr, lockere humose Erde, eher flacher Topf.")
        .with_signs("Braune, knusprige Blattränder = trockene Luft oder Leitungswasser; eingerollte Blätter = Durst/Hitze; gelbe Blätter = Staunässe; blasse Blätter = zu wenig Licht.")
        .with_toxicity(Toxicity::NonToxic),

    grow("calathea-zebrina", "Zebra-Korbmarante", "Goeppertia zebrina", &["Calathea zebrina", "Zebra Plant", "Zebra-Korbmarante"], GrowthForm::Foliage)
        .with_light(LightLevel::Indirect)
        .with_interval(6)
        .with_amount(220)
        .with_factors(0.8, 1.5)
        .with_fert(Some(30))
        .with_water(WaterQuality::Distilled)
        .with_notes("Nur destilliertes Wasser oder Regenwasser. Hell-indirekt, hohe Luftfeuchte, gleichmäßig feucht ohne Staunässe; Blätter abends einrollen = normal. Weiches Wasser verhindert braune Ränder. Alle 4 Wochen schwach düngen. Umtopfen: alle 1-2 Jahre im Frühjahr, lockere humose Erde, flacher Topf.")
        .with_signs("Braune Ränder = Leitungswasser oder trockene Luft; gelbe Blätter = Staunässe; eingerollte Blätter = Durst; blasse Blätter = zu wenig Licht.")
        .with_toxicity(Toxicity::NonToxic),

    grow("ctenanthe-burle-marxii", "Fischgräten-Ctenanthe", "Ctenanthe burle-marxii", &["Ctenanthe burle-marxii", "Fishbone Prayer Plant"], GrowthForm::Foliage)
        .with_interval(6)
        .with_amount(200)
        .with_factors(0.8, 1.5)
        .with_fert(Some(30))
        .with_water(WaterQuality::Distilled),
    grow("stromanthe-triostar", "Dreifarbige Stromanthe", "Stromanthe sanguinea 'Triostar'", &["Stromanthe Triostar", "Triostar", "Stromanthe sanguinea"], GrowthForm::Foliage)
        .with_light(LightLevel::Indirect)
        .with_interval(6)
        .with_amount(200)
        .with_factors(0.8, 1.5)
        .with_fert(Some(30))
        .with_water(WaterQuality::Distilled)
        .with_notes("Hell-indirekt bis hell, keine direkte Mittagssonne; gutes Licht hält die rosa Unterseiten kräftig. Nur destilliertes Wasser/Regenwasser, hohe Luftfeuchte, gleichmäßig feucht ohne Staunässe. Blätter falten sich abends = normal. Alle 4 Wochen schwach düngen. Umtopfen: alle 1-2 Jahre im Frühjahr, lockere humose Erde.")
        .with_signs("Braune Spitzen = trockene Luft oder Leitungswasser; blasse Blätter = zu dunkel; gelbe Blätter = Staunässe; eingerollte Blätter = Durst.")
        .with_toxicity(Toxicity::NonToxic),

    grow("dracaena-reflexa", "Reflexa-Drachenbaum", "Dracaena reflexa", &["Song of India", "Dracaena reflexa", "Reflexa-Drachenbaum"], GrowthForm::Woody)
        .with_interval(10)
        .with_amount(250)
        .with_factors(0.85, 1.8)
        .with_fert(Some(30))
        .with_water(WaterQuality::Distilled)
        .with_toxicity(Toxicity::MildlyToxic),
    grow("dracaena-fragrans", "Duft-Drachenbaum", "Dracaena fragrans", &["Corn Plant", "Massangeana", "Duft-Drachenbaum", "Dracaena fragrans"], GrowthForm::Woody)
        .with_light(LightLevel::Indirect)
        .with_interval(10)
        .with_amount(300)
        .with_factors(0.85, 1.9)
        .with_fert(Some(30))
        .with_water(WaterQuality::Distilled)
        .with_notes("Hell-indirekt, verträgt auch etwas weniger Licht. Fluoridempfindlich wie alle Dracaena: destilliertes Wasser oder Regenwasser verwenden. Obere 4-5 cm antrocknen lassen, dann gründlich gießen; im Winter deutlich seltener. Blätter gelegentlich abwischen. Alle 4-6 Wochen schwach düngen. Umtopfen: alle 2-3 Jahre im Frühjahr, eine Nummer größer, drainierende Erde.")
        .with_signs("Braune Blattspitzen = Fluorid/Salze oder trockene Luft; gelbe untere Blätter = zu nass oder normal; weicher Stamm = Wurzelfäule.")
        .with_toxicity(Toxicity::MildlyToxic),

    grow("dracaena-sanderiana", "Glücksbambus", "Dracaena sanderiana", &["Lucky Bamboo", "Glücksbambus", "Dracaena sanderiana"], GrowthForm::Woody)
        .with_light(LightLevel::Indirect)
        .with_interval(7)
        .with_amount(150)
        .with_factors(0.85, 1.6)
        .with_fert(Some(60))
        .with_water(WaterQuality::Distilled)
        .with_toxicity(Toxicity::MildlyToxic),
    grow("aglaonema-silver-bay", "Silber-Kolbenfaden", "Aglaonema commutatum 'Silver Bay'", &["Aglaonema Silver Bay", "Aglaonema commutatum"], GrowthForm::Foliage)
        .with_light(LightLevel::Indirect)
        .with_interval(9)
        .with_amount(220)
        .with_factors(0.85, 1.8)
        .with_fert(Some(30))
        .with_water(WaterQuality::Filtered)
        .with_notes("Hell-indirekt bis halbschattig, keine direkte Sonne; verträgt auch weniger Licht. Obere 2-3 cm antrocknen lassen, dann gründlich gießen, keine Staunässe. Weiches/gefiltertes Wasser, normale bis hohe Luftfeuchte. Im Winter seltener und nicht düngen. Alle 4-6 Wochen schwach düngen. Milchsaft giftig für Haustiere/Kinder. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Nummer größer, lockere Erde.")
        .with_signs("Gelbe Blätter bei nasser Erde = Überwässerung; braune Ränder = trockene Luft oder Kälte; blasse Blätter = zu wenig Licht; schwarze weiche Stiele = Wurzelfäule.")
        .with_toxicity(Toxicity::Toxic),

    grow("dieffenbachia-amoena", "Amoena-Dieffenbachie", "Dieffenbachia seguine 'Amoena'", &["Dieffenbachia Amoena", "Dieffenbachia maculata", "Amoena-Dieffenbachie"], GrowthForm::Aroid)
        .with_interval(7)
        .with_amount(250)
        .with_factors(0.85, 1.8)
        .with_fert(Some(30))
        .with_toxicity(Toxicity::Toxic),
    grow("homalomena-rubescens", "Rötliches Schildblatt", "Homalomena rubescens", &["Homalomena rubescens", "Schildblatt"], GrowthForm::Aroid)
        .with_interval(7)
        .with_amount(220)
        .with_factors(0.85, 1.7)
        .with_fert(Some(30))
        .with_toxicity(Toxicity::Toxic),
    grow("coleus", "Buntnessel", "Coleus scutellarioides", &["Coleus", "Plectranthus scutellarioides", "Buntnessel"], GrowthForm::Foliage)
        .with_light(LightLevel::Bright)
        .with_interval(4)
        .with_amount(180)
        .with_factors(0.85, 1.7)
        .with_fert(Some(14))
        .with_water(WaterQuality::Tap)
        .with_notes("Hell bis halbschattig, keine pralle Mittagssonne; kräftige Farben brauchen gutes Licht. Gleichmäßig feucht halten, obere 1 cm antrocknen lassen, keine Staunässe. Triebspitzen und Blütenansätze regelmäßig entfernen, damit die Pflanze buschig bleibt. Alle 2 Wochen schwach düngen. Für Haustiere giftig. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Nummer größer, lockere nahrhafte Erde; Stecklinge bewurzeln leicht.")
        .with_signs("Welke Blätter = Durst; gelbe Blätter = Staunässe; blasse Farben und lange Triebe = zu wenig Licht; braune Spitzen = Sonnenbrand oder Salz.")
        .with_toxicity(Toxicity::Toxic),

    grow("hypoestes-phyllostachya", "Tupfenblatt", "Hypoestes phyllostachya", &["Polka Dot Plant", "Flamingo Plant", "Hypoestes phyllostachya"], GrowthForm::Foliage)
        .with_light(LightLevel::Bright)
        .with_interval(4)
        .with_amount(150)
        .with_factors(0.85, 1.5)
        .with_fert(Some(30))
        .with_water(WaterQuality::Tap)
        .with_notes("Hell-indirekt, keine pralle Sonne; bei zu wenig Licht verblassen die Tupfen. Gleichmäßig feucht halten, obere 1 cm antrocknen lassen, keine Staunässe. Triebspitzen regelmäßig einkneifen, sonst wird die Pflanze lang und kahl. Hohe Luftfeuchte hilft. Alle 3-4 Wochen schwach düngen. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Nummer größer, lockere Erde; aus Stecklingen leicht nachzuziehen.")
        .with_signs("Welke Blätter = Durst; gelbe Blätter = Staunässe; blasse Tupfen und lange Triebe = zu wenig Licht; braune Spitzen = trockene Luft.")
        .with_toxicity(Toxicity::NonToxic),

    grow("pilea-cadierei", "Aluminiumpflanze", "Pilea cadierei", &["Aluminum Plant", "Pilea cadierei"], GrowthForm::Foliage)
        .with_interval(5)
        .with_amount(150)
        .with_factors(0.85, 1.6)
        .with_fert(Some(30)),
    grow("hoya-kerrii", "Herzblatt-Hoya", "Hoya kerrii", &["Sweetheart Hoya", "Valentine Hoya", "Herzblatt-Hoya"], GrowthForm::Succulent)
        .with_interval(14)
        .with_amount(120)
        .with_factors(0.8, 2.0)
        .with_fert(Some(60))
        .with_notes("Hell-indirekt mit etwas Morgen-/Abendsonne. Substrat zwischen den Gaben fast vollständig trocknen lassen; die Herzblatt-Hoya ist sukkulent und toleriert Trockenheit besser als Nässe. Im Winter sehr sparsam gießen. Im Sommer alle 4-6 Wochen schwach düngen. Umtopfen: nur alle 2-3 Jahre im Frühjahr, eine Nummer größer, sehr lockere Erde mit Perlite.")
        .with_signs("Runzelige, weiche Blätter = Durst; gelbe, abfallende Blätter = Staunässe; keine Blüten = zu wenig Licht; klebrige Blätter = Wollläuse."),
    grow("peperomia-argyreia", "Wassermelonen-Peperomie", "Peperomia argyreia", &["Watermelon Peperomia", "Peperomia argyreia", "Wassermelonen-Peperomie"], GrowthForm::Foliage)
        .with_interval(8)
        .with_amount(120)
        .with_factors(0.85, 1.7)
        .with_fert(Some(60))
        .with_notes("Hell-indirekt, keine direkte Mittagssonne. Obere 1-2 cm antrocknen lassen, dann mäßig gießen; kleine Töpfe und flache Wurzeln, keine Staunässe. Blätter nicht von oben benetzen. Alle 6-8 Wochen schwach düngen. Umtopfen: alle 1-2 Jahre im Frühjahr, nur eine Nummer größer, lockere Erde.")
        .with_signs("Gelbe, matschige Blätter = Überwässerung; welke Blätter bei trockener Erde = Durst; blasse Blätter = zu wenig Licht; braune Flecken = Sonnenbrand oder Kälte."),
    grow("phlebodium-aureum", "Blauer Farn", "Phlebodium aureum", &["Blue Star Fern", "Phlebodium aureum", "Blauer Farn"], GrowthForm::Fern)
        .with_interval(7)
        .with_amount(200)
        .with_factors(0.8, 1.7)
        .with_fert(Some(42))
        .with_water(WaterQuality::Filtered)
        .with_notes("Hell-indirekt, keine direkte Sonne. Gleichmäßig leicht feucht halten, obere Schicht antrocknen lassen, hohe Luftfeuchte; weiches Wasser verwenden. Epiphytisch wachsende Art, lockere Erde mit Rinde und Perlite. Alle 4-6 Wochen schwach düngen. Umtopfen: alle 2 Jahre im Frühjahr, eine Nummer größer, luftige drainierende Erde.")
        .with_signs("Braune, knusprige Wedel = trockene Luft; gelbe Wedel = Staunässe; graue schlaffe Wedel = ausgetrocknet; braune Flecken = Sonnenbrand."),
    grow("pellaea-rotundifolia", "Rundblättriger Tüpfelfarn", "Pellaea rotundifolia", &["Button Fern", "Pellaea rotundifolia"], GrowthForm::Fern)
        .with_interval(5)
        .with_amount(150)
        .with_factors(0.85, 1.6)
        .with_fert(Some(42)),
    grow("polypodium-vulgare", "Gewöhnlicher Tüpfelfarn", "Polypodium vulgare", &["Common Polypody", "Polypodium vulgare"], GrowthForm::Fern)
        .with_interval(6)
        .with_amount(180)
        .with_factors(0.85, 1.8)
        .with_fert(Some(42)),
    grow("asplenium-bulbiferum", "Brutblattfarn", "Asplenium bulbiferum", &["Mother Fern", "Hen and Chicken Fern", "Asplenium bulbiferum"], GrowthForm::Fern)
        .with_interval(3)
        .with_amount(200)
        .with_factors(0.85, 1.5)
        .with_fert(Some(30))
        .with_water(WaterQuality::Filtered),
    grow("cyrtomium-falcatum", "Ilexfarn", "Cyrtomium falcatum", &["Holly Fern", "Cyrtomium falcatum", "Ilexfarn"], GrowthForm::Fern)
        .with_interval(5)
        .with_amount(200)
        .with_factors(0.85, 1.6)
        .with_fert(Some(42)),
    grow("blechnum-gibbum", "Zwerg-Ochsenzunge", "Blechnum gibbum", &["Dwarf Tree Fern", "Blechnum gibbum"], GrowthForm::Fern)
        .with_interval(4)
        .with_amount(200)
        .with_factors(0.85, 1.5)
        .with_fert(Some(30))
        .with_water(WaterQuality::Filtered),
    grow("microsorum-diversifolium", "Känguru-Farn", "Microsorum diversifolium", &["Kangaroo Fern", "Microsorum diversifolium"], GrowthForm::Fern)
        .with_interval(5)
        .with_amount(200)
        .with_factors(0.85, 1.6)
        .with_fert(Some(42)),
    grow("didymochlaena-truncatula", "Goldschuppenfarn", "Didymochlaena truncatula", &["Mahogany Fern", "Didymochlaena truncatula"], GrowthForm::Fern)
        .with_interval(4)
        .with_amount(220)
        .with_factors(0.85, 1.5)
        .with_fert(Some(30))
        .with_water(WaterQuality::Filtered),
    grow("chamaerops-humilis", "Europäische Zwergpalme", "Chamaerops humilis", &["European Fan Palm", "Chamaerops humilis", "Zwergpalme"], GrowthForm::Palm)
        .with_light(LightLevel::Direct)
        .with_interval(10)
        .with_amount(250)
        .with_factors(0.8, 1.8)
        .with_fert(Some(30)),
    grow("trachycarpus-fortunei", "Hanfpalme", "Trachycarpus fortunei", &["Windmill Palm", "Chusan Palm", "Trachycarpus fortunei"], GrowthForm::Palm)
        .with_light(LightLevel::Bright)
        .with_interval(7)
        .with_amount(300)
        .with_factors(0.8, 1.9)
        .with_fert(Some(30)),
    grow("washingtonia-filifera", "Kalifornische Fächerpalme", "Washingtonia filifera", &["California Fan Palm", "Washingtonia filifera"], GrowthForm::Palm)
        .with_light(LightLevel::Direct)
        .with_interval(7)
        .with_amount(350)
        .with_factors(0.8, 1.8)
        .with_fert(Some(30)),
    grow("phoenix-canariensis", "Kanarische Dattelpalme", "Phoenix canariensis", &["Canary Island Date Palm", "Phoenix canariensis"], GrowthForm::Palm)
        .with_light(LightLevel::Direct)
        .with_interval(7)
        .with_amount(400)
        .with_factors(0.8, 1.8)
        .with_fert(Some(30)),
    grow("livistona-chinensis", "Chinesische Fächerpalme", "Livistona chinensis", &["Chinese Fan Palm", "Livistona chinensis"], GrowthForm::Palm)
        .with_light(LightLevel::Bright)
        .with_interval(8)
        .with_amount(300)
        .with_factors(0.8, 1.7)
        .with_fert(Some(30)),
    grow("rhapis-excelsa", "Rundblattpalme", "Rhapis excelsa", &["Bamboo Palm", "Lady Palm", "Rhapis excelsa"], GrowthForm::Palm)
        .with_light(LightLevel::Indirect)
        .with_interval(8)
        .with_amount(250)
        .with_factors(0.8, 1.7)
        .with_fert(Some(30)),
    grow("butia-capitata", "Geleepalme", "Butia capitata", &["Jelly Palm", "Butia Palm", "Butia capitata"], GrowthForm::Palm)
        .with_light(LightLevel::Direct)
        .with_interval(8)
        .with_amount(350)
        .with_factors(0.8, 1.9)
        .with_fert(Some(30)),
    grow("syagrus-romanzoffiana", "Königspalme", "Syagrus romanzoffiana", &["Queen Palm", "Syagrus romanzoffiana"], GrowthForm::Palm)
        .with_light(LightLevel::Bright)
        .with_interval(6)
        .with_amount(350)
        .with_factors(0.8, 1.7)
        .with_fert(Some(30)),
    grow("dypsis-lutescens", "Areca-Palme", "Dypsis lutescens", &["Golden Cane Palm", "Areca Palm", "Chrysalidocarpus lutescens"], GrowthForm::Palm)
        .with_interval(5)
        .with_amount(300)
        .with_factors(0.8, 1.6)
        .with_fert(Some(30))
        .with_water(WaterQuality::Filtered)
        .with_notes("Hell-indirekt bis sonnig, hohe Luftfeuchte; gleichmäßig feucht halten, obere 1-2 cm antrocknen lassen, keine Staunässe. Weiches Wasser verwenden. Im Sommer alle 2-4 Wochen schwach düngen. Umtopfen: alle 2 Jahre im Frühjahr, eine Nummer größer, lockere drainierende Erde; mehrere Stämme zusammen lassen.")
        .with_signs("Braune Blattspitzen = Salze/Fluorid oder trockene Luft; gelbe Wedel = zu nass; Gespinste = Spinnmilben; braune untere Wedel = normal alternd."),
    grow("howea-forsteriana", "Kentia-Palme", "Howea forsteriana", &["Kentia Palm", "Thatch Palm", "Howea forsteriana"], GrowthForm::Palm)
        .with_interval(10)
        .with_amount(300)
        .with_factors(0.8, 1.7)
        .with_fert(Some(30))
        .with_water(WaterQuality::Filtered)
        .with_notes("Hell-indirekt bis leicht sonnig, verträgt auch etwas weniger Licht. Obere 3 cm Erde antrocknen lassen, dann gründlich gießen; im Winter seltener. Weiches Wasser, Wedel gelegentlich abduschen. Alle 4 Wochen schwach düngen. Umtopfen: alle 2-3 Jahre im Frühjahr, nur eine Nummer größer, drainierende Palmenerde, nicht zu tief setzen.")
        .with_signs("Braune Blattspitzen = Salze/Fluorid, trockene Luft oder Zugluft; gelbe Wedel = zu nass oder Nährstoffmangel; Gespinste = Spinnmilben; braune untere Wedel = normal alternd."),
    grow("dendrobium-nobile", "Dendrobium-Orchidee", "Dendrobium nobile", &["Dendrobium", "Dendrobium nobile"], GrowthForm::Orchid)
        .with_light(LightLevel::Bright)
        .with_interval(7)
        .with_amount(150)
        .with_factors(0.85, 1.4)
        .with_fert(Some(14))
        .with_water(WaterQuality::Filtered)
        .with_notes("Hell bis hell-indirekt mit etwas Morgen-/Abendsonne. In grober Rinde/Orchideensubstrat, nicht in Blumenerde. Im Sommer wöchentlich gründlich durchspülen und gut abtropfen lassen; im Herbst/Winter kühler, heller und deutlich trockener halten (Ruhezeit für die Blüte). Alle 2 Wochen schwach düngen, in der Ruhezeit pausieren. Umtopfen: alle 2-3 Jahre nach der Blüte in frische Rinde.")
        .with_signs("Welke, ledrige Blätter = Durst oder Wurzelfäule; gelbe Blätter = zu viel Licht; schlaffe, nicht ausreifende Triebe = zu warm/zu feucht im Winter; keine Blüten = fehlende kühle Trockenruhe.")
        .with_toxicity(Toxicity::NonToxic),

    grow("cymbidium", "Cymbidium-Orchidee", "Cymbidium hybridum", &["Cymbidium", "Boat Orchid"], GrowthForm::Orchid)
        .with_light(LightLevel::Bright)
        .with_interval(6)
        .with_amount(250)
        .with_factors(0.85, 1.5)
        .with_fert(Some(14)),
    grow("oncidium", "Tanzende Dame", "Oncidium hybridum", &["Oncidium", "Dancing Lady Orchid", "Tanzende Dame"], GrowthForm::Orchid)
        .with_interval(6)
        .with_amount(150)
        .with_factors(0.85, 1.4)
        .with_fert(Some(14)),
    grow("cattleya", "Cattleya-Orchidee", "Cattleya hybrida", &["Cattleya", "Corsage Orchid"], GrowthForm::Orchid)
        .with_light(LightLevel::Bright)
        .with_interval(7)
        .with_amount(150)
        .with_factors(0.85, 1.4)
        .with_fert(Some(14)),
    grow("vanda", "Vanda-Orchidee", "Vanda hybrida", &["Vanda", "Vanda Orchid"], GrowthForm::Orchid)
        .with_light(LightLevel::Bright)
        .with_interval(4)
        .with_amount(150)
        .with_factors(0.9, 1.3)
        .with_fert(Some(14))
        .with_water(WaterQuality::Filtered),
    grow("zygopetalum", "Zygopetalum-Orchidee", "Zygopetalum hybridum", &["Zygopetalum", "Zygopetalum Orchid"], GrowthForm::Orchid)
        .with_interval(7)
        .with_amount(150)
        .with_factors(0.85, 1.4)
        .with_fert(Some(14)),
    grow("guzmania", "Guzmania", "Guzmania lingulata", &["Guzmania", "Scarlet Star", "Bromelie"], GrowthForm::Flowering)
        .with_light(LightLevel::Indirect)
        .with_interval(7)
        .with_amount(150)
        .with_factors(0.85, 1.6)
        .with_fert(Some(60))
        .with_water(WaterQuality::Filtered),
    grow("tillandsia", "Luftpflanze", "Tillandsia ionantha", &["Air Plant", "Tillandsia", "Luftpflanze"], GrowthForm::Foliage)
        .with_light(LightLevel::Bright)
        .with_interval(3)
        .with_amount(80)
        .with_factors(0.8, 1.5)
        .with_fert(Some(60))
        .with_water(WaterQuality::Filtered)
        .with_notes("Luftpflanze ohne Erde: hell bis hell-indirekt, viel Luftbewegung, keine pralle Mittagssonne. Etwa wöchentlich 20-30 Minuten in weiches Wasser tauchen, dann kopfüber gut abtropfen lassen (kein Wasser in der Rosette). Im Winter seltener besprühen/tauchen. Alle 4-6 Wochen extrem verdünnten Orchideendünger. Umtopfen: nicht in Blumenerde topfen; alle 1-2 Jahre teilen oder auf neues Holz/Substrat binden.")
        .with_signs("Vertrocknete, eingerollte Blätter = zu wenig Wasser; schwarze matschige Basis = Wasser in der Rosette/zu lange nass; blasse Blätter = zu viel Sonne; braune Spitzen = Salz oder trockene Luft.")
        .with_toxicity(Toxicity::NonToxic),

    grow("aechmea", "Lanzenbromelie", "Aechmea fasciata", &["Aechmea", "Silver Vase", "Lanzenbromelie"], GrowthForm::Flowering)
        .with_light(LightLevel::Indirect)
        .with_interval(7)
        .with_amount(180)
        .with_factors(0.85, 1.7)
        .with_fert(Some(60))
        .with_water(WaterQuality::Filtered),
    grow("neoregelia", "Nestbromelie", "Neoregelia carolinae", &["Neoregelia", "Blushing Bromeliad", "Nestbromelie"], GrowthForm::Foliage)
        .with_light(LightLevel::Bright)
        .with_interval(7)
        .with_amount(180)
        .with_factors(0.85, 1.7)
        .with_fert(Some(60))
        .with_water(WaterQuality::Filtered),
    grow("vriesea", "Flammenbromelie", "Vriesea splendens", &["Vriesea", "Flaming Sword", "Flammenbromelie"], GrowthForm::Flowering)
        .with_light(LightLevel::Indirect)
        .with_interval(7)
        .with_amount(180)
        .with_factors(0.85, 1.7)
        .with_fert(Some(60))
        .with_water(WaterQuality::Filtered),
    grow("cryptanthus", "Erdstern", "Cryptanthus bivittatus", &["Earth Star", "Cryptanthus", "Erdstern"], GrowthForm::Foliage)
        .with_light(LightLevel::Bright)
        .with_interval(8)
        .with_amount(120)
        .with_factors(0.85, 1.7)
        .with_fert(Some(60)),
    grow("aeonium", "Aeonium", "Aeonium arboreum", &["Aeonium", "Dickblatt", "Houseleek Tree"], GrowthForm::Succulent)
        .with_interval(14)
        .with_amount(150)
        .with_factors(0.8, 1.6)
        .with_fert(Some(90)),
    grow("pachyphytum-oviferum", "Mondsteine", "Pachyphytum oviferum", &["Moonstones", "Sugar Almonds", "Pachyphytum oviferum"], GrowthForm::Succulent)
        .with_interval(18)
        .with_amount(100)
        .with_factors(0.75, 1.9)
        .with_fert(Some(90)),
    grow("cotyledon-orbiculata", "Wachskerze", "Cotyledon orbiculata", &["Pig's Ear", "Cotyledon orbiculata", "Wachskerze"], GrowthForm::Succulent)
        .with_interval(16)
        .with_amount(150)
        .with_factors(0.8, 1.8)
        .with_fert(Some(90))
        .with_toxicity(Toxicity::MildlyToxic),
    grow("curio-rowleyanus", "Erbsenpflanze", "Curio rowleyanus", &["String of Pearls", "Senecio rowleyanus", "Erbsenpflanze"], GrowthForm::Succulent)
        .with_light(LightLevel::Bright)
        .with_interval(16)
        .with_amount(100)
        .with_factors(0.8, 1.9)
        .with_fert(Some(90))
        .with_water(WaterQuality::Tap)
        .with_notes("Hell bis vollsonnig, aber vor praller Mittagssonne schützen. Erbsenförmige Blätter speichern Wasser: Substrat zwischen den Gaben komplett trocknen lassen, im Winter nur alle 4-6 Wochen. Flache Töpfe, sehr durchlässige Kakteenerde, keine Staunässe. Blätter nicht dauerhaft nass halten. 2-3x in der Wachstumszeit mit Sukkulentendünger. Für Haustiere giftig. Umtopfen: alle 2 Jahre im Frühjahr in mineralisches Substrat; Stecklinge leicht bewurzeln.")
        .with_signs("Runzelige, geschrumpfte Blätter = Durst; weiche, glasige Blätter = Überwässerung; lange kahle Triebe = zu wenig Licht; Blattabfall bei Nässe = Wurzelfäule.")
        .with_toxicity(Toxicity::MildlyToxic),

    grow("ceropegia-woodii", "Leuchterblume", "Ceropegia woodii", &["String of Hearts", "Chain of Hearts", "Leuchterblume"], GrowthForm::Succulent)
        .with_light(LightLevel::Bright)
        .with_interval(14)
        .with_amount(100)
        .with_factors(0.82, 1.9)
        .with_fert(Some(90))
        .with_water(WaterQuality::Tap)
        .with_notes("Hell bis hell-indirekt mit etwas Morgen-/Abendsonne. Sukkulente, hängende Triebe mit herzförmigen Blättern: Substrat zwischen den Gaben komplett trocknen lassen, dann durchdringend gießen; im Winter nur sparsam. Flache, breite Töpfe und lockere Kakteenerde. 2-3x in der Wachstumszeit mit Sukkulentendünger. Umtopfen: alle 2 Jahre im Frühjahr in mineralisches Substrat; Knollen/Stecklinge können abgetrennt werden.")
        .with_signs("Weiche, glasige Blätter = Überwässerung; dünne, runzelige Blätter = Durst; lange kahle Triebe = zu wenig Licht; braune Flecken = Sonnenbrand.")
        .with_toxicity(Toxicity::NonToxic),

    grow("dischidia-ruscifolia", "Million Hearts", "Dischidia ruscifolia", &["Million Hearts", "Dischidia ruscifolia"], GrowthForm::Foliage)
        .with_light(LightLevel::Bright)
        .with_interval(10)
        .with_amount(100)
        .with_factors(0.85, 1.8)
        .with_fert(Some(60)),
    grow("euphorbia-milii", "Christusdorn", "Euphorbia milii", &["Crown of Thorns", "Euphorbia milii", "Christusdorn"], GrowthForm::Succulent)
        .with_light(LightLevel::Direct)
        .with_interval(14)
        .with_amount(150)
        .with_factors(0.8, 1.8)
        .with_fert(Some(60))
        .with_toxicity(Toxicity::Toxic),
    grow("euphorbia-trigona", "Afrikanischer Milchbaum", "Euphorbia trigona", &["African Milk Tree", "Euphorbia trigona", "Milchbaum"], GrowthForm::Succulent)
        .with_light(LightLevel::Bright)
        .with_interval(16)
        .with_amount(180)
        .with_factors(0.8, 1.9)
        .with_fert(Some(90))
        .with_toxicity(Toxicity::Toxic),
    grow("hylocereus-undatus", "Drachenfrucht-Kaktus", "Hylocereus undatus", &["Dragon Fruit Cactus", "Pitaya", "Hylocereus undatus"], GrowthForm::Cactus)
        .with_light(LightLevel::Bright)
        .with_interval(10)
        .with_amount(150)
        .with_factors(0.8, 1.5)
        .with_fert(Some(60)),
    grow("opuntia-microdasys", "Kaninchenohr-Kaktus", "Opuntia microdasys", &["Bunny Ears Cactus", "Opuntia microdasys", "Kaninchenohr"], GrowthForm::Cactus)
        .with_light(LightLevel::Direct)
        .with_interval(21)
        .with_amount(100)
        .with_factors(0.6, 1.6)
        .with_fert(Some(90))
        .with_water(WaterQuality::Tap)
        .with_notes("Vollsonnig und sehr hell. Nur gießen, wenn das Substrat völlig trocken ist, dann durchdringend wässern und vollständig abtrocknen lassen; im Winter fast kein Wasser. Mineralisches Kakteensubstrat, gute Drainage. Die feinen Glochiden nicht berühren (Hautreizung), beim Umgang Handschuhe verwenden. 1-2x in der Wachstumszeit mit Kaktusdünger. Umtopfen: alle 3-4 Jahre im Frühjahr, nur eine Nummer größer, mit Handschuhen; danach eine Woche trocken halten.")
        .with_signs("Weiche, schwarze Stellen = Fäule; geschrumpfte, dünne Scheiben = Durst; gelbes, langgezogenes Wachstum = zu wenig Licht; abfallende Scheiben = Kälte oder Nässe.")
        .with_toxicity(Toxicity::NonToxic),

    grow("mammillaria-elongata", "Goldkugelkaktus", "Mammillaria elongata", &["Ladyfinger Cactus", "Gold Lace Cactus", "Mammillaria elongata"], GrowthForm::Cactus)
        .with_light(LightLevel::Direct)
        .with_interval(21)
        .with_amount(90)
        .with_factors(0.6, 1.7)
        .with_fert(Some(90)),
    grow("echinopsis-chamaecereus", "Erdnusskaktus", "Echinopsis chamaecereus", &["Peanut Cactus", "Chamaecereus silvestrii", "Erdnusskaktus"], GrowthForm::Cactus)
        .with_light(LightLevel::Bright)
        .with_interval(18)
        .with_amount(90)
        .with_factors(0.65, 1.8)
        .with_fert(Some(90)),
    grow("aloe-juvenna", "Zwerg-Aloe", "Aloe juvenna", &["Tiger Tooth Aloe", "Aloe juvenna", "Zwerg-Aloe"], GrowthForm::Succulent)
        .with_light(LightLevel::Bright)
        .with_interval(18)
        .with_amount(120)
        .with_factors(0.75, 1.9)
        .with_fert(Some(90))
        .with_toxicity(Toxicity::MildlyToxic),
    grow("sedum-adolphi", "Gold-Sedum", "Sedum adolphi", &["Golden Sedum", "Sedum adolphi", "Gold-Sedum"], GrowthForm::Succulent)
        .with_light(LightLevel::Bright)
        .with_interval(14)
        .with_amount(100)
        .with_factors(0.75, 1.9)
        .with_fert(Some(90)),
    grow("echeveria-pulvinata", "Samt-Echeverie", "Echeveria pulvinata", &["Chenille Plant", "Echeveria pulvinata", "Samt-Echeverie"], GrowthForm::Succulent)
        .with_light(LightLevel::Bright)
        .with_interval(16)
        .with_amount(100)
        .with_factors(0.75, 1.9)
        .with_fert(Some(90)),
    grow("sansevieria-cylindrica", "Zylindrischer Bogenhanf", "Dracaena angolensis", &["Sansevieria cylindrica", "Cylindrical Snake Plant", "Zylindrischer Bogenhanf"], GrowthForm::Succulent)
        .with_light(LightLevel::Bright)
        .with_interval(18)
        .with_amount(180)
        .with_factors(0.8, 2.0)
        .with_fert(Some(60))
        .with_water(WaterQuality::Distilled)
        .with_notes("Sehr hell bis sonnig, verträgt aber auch Halbschatten. Erst gießen, wenn das Substrat komplett durchgetrocknet ist; im Winter nur alle 4-8 Wochen. Weiches oder destilliertes Wasser verwenden. Nur in der Wachstumszeit halb dosiert düngen. Umtopfen: alle 3-4 Jahre im Frühjahr, flacher Topf mit Kakteenerde, nur eine Nummer größer.")
        .with_signs("Weiche, gelbe oder umknickende Blätter = Überwässerung/Wurzelfäule; runzelige Blätter = Durst; braune Spitzen = unregelmäßiges Gießen oder Leitungswasser.")
        .with_toxicity(Toxicity::MildlyToxic),
    grow("rhipsalis-baccifera", "Rutenkaktus", "Rhipsalis baccifera", &["Mistletoe Cactus", "Rhipsalis baccifera", "Rutenkaktus"], GrowthForm::Cactus)
        .with_light(LightLevel::Indirect)
        .with_interval(8)
        .with_amount(150)
        .with_factors(0.85, 1.5)
        .with_fert(Some(60))
        .with_water(WaterQuality::Filtered)
        .with_notes("Hell-indirekt ohne direkte Mittagssonne. Als epiphytischer Kaktus gleichmäßig leicht feucht halten, obere Schicht antrocknen lassen, keine Staunässe; hohe Luftfeuchte. Weiches Wasser verwenden. Alle 4-6 Wochen schwach düngen. Umtopfen: alle 2 Jahre im Frühjahr, eine Nummer größer, lockere Rinden-/Kakteenerde.")
        .with_signs("Gelbe, matschige Triebe = Staunässe; dünne, runzelige Triebe = Durst; rötliche Verfärbung = zu viel Sonne; keine Verzweigung = zu wenig Licht."),
    grow("camellia-japonica", "Kamelie", "Camellia japonica", &["Camellia", "Common Camellia", "Kamelie"], GrowthForm::Woody)
        .with_light(LightLevel::Bright)
        .with_interval(5)
        .with_amount(300)
        .with_factors(0.85, 1.4)
        .with_fert(Some(30))
        .with_water(WaterQuality::Filtered)
        .with_notes("Hell-indirekt bis hell, im Sommer vor praller Mittagssonne schützen; kühle Winterruhe (ca. 5-12 °C) fördert die Blüte. Saure, humose, gut durchlässige und gleichmäßig feuchte Erde; Regenwasser/gefiltertes Wasser verwenden. Nicht austrocknen lassen, keine Staunässe. Im Frühjahr/Sommer alle 4 Wochen sauren Dünger, im Winter pausieren. Umtopfen: alle 2-3 Jahre nach der Blüte im Frühjahr in saure Kamelien-/Rhododendronerde.")
        .with_signs("Gelbe Blätter mit grünen Adern = Kalkmangel; Knospenabfall = Trockenheit, Hitze oder Standortwechsel; braune Blattränder = Sonnenbrand/Wind; dunkle Flecken = Staunässe oder Pilz.")
        .with_toxicity(Toxicity::NonToxic),

    grow("gardenia-jasminoides", "Gardenie", "Gardenia jasminoides", &["Gardenia", "Cape Jasmine", "Gardenie"], GrowthForm::Woody)
        .with_light(LightLevel::Bright)
        .with_interval(4)
        .with_amount(250)
        .with_factors(0.85, 1.4)
        .with_fert(Some(21))
        .with_water(WaterQuality::Filtered)
        .with_notes("Hell-indirekt bis hell, keine pralle Mittagssonne; kühle Nächte fördern Knospen. Saures, gut durchlässiges, gleichmäßig feuchtes Substrat, hohe Luftfeuchte. Kalkempfindlich: Regenwasser oder gefiltertes Wasser verwenden. Während der Blüte alle 2 Wochen sauren Dünger (Eisen), im Winter pausieren. Für Haustiere giftig. Umtopfen: alle 2 Jahre im Frühjahr in saure Rhododendron-Erde, Wurzelballen nicht zerstören.")
        .with_signs("Gelbe Blätter mit grünen Adern = Eisenmangel/Kalk; Knospenabfall = Trockenheit, Zugluft oder Standortwechsel; braune Spitzen = trockene Luft; gelbe Blätter bei nasser Erde = Staunässe.")
        .with_toxicity(Toxicity::Toxic),

    grow("jasminum-sambac", "Arabischer Jasmin", "Jasminum sambac", &["Arabian Jasmine", "Sambac Jasmine", "Arabischer Jasmin"], GrowthForm::Woody)
        .with_light(LightLevel::Bright)
        .with_interval(4)
        .with_amount(250)
        .with_factors(0.85, 1.5)
        .with_fert(Some(21)),
    grow("bougainvillea", "Bougainvillea", "Bougainvillea glabra", &["Bougainvillea", "Paper Flower", "Drillingsblume"], GrowthForm::Woody)
        .with_light(LightLevel::Direct)
        .with_interval(5)
        .with_amount(350)
        .with_factors(0.8, 1.8)
        .with_fert(Some(21))
        .with_water(WaterQuality::Tap)
        .with_notes("Vollsonnig, mindestens 5-6 Stunden direkte Sonne; je sonniger, desto reicher die Blüte. Substrat zwischen den Gaben antrocknen lassen, dann durchdringend gießen; im Winter kühler und sparsamer. Zu viel Wasser fördert nur Blätter. In der Wachstums- und Blütezeit alle 2-3 Wochen Dünger mit mehr Phosphor/Kalium. Rückschnitt nach der Blüte. Milchsaft reizt Haut/Schleimhaut. Umtopfen: alle 2 Jahre im Frühjahr, eine Nummer größer, durchlässige Erde.")
        .with_signs("Wenig Blüten und viel Laub = zu wenig Sonne oder zu viel Wasser; gelbe Blätter = Staunässe; Blattabwurf = Kälte/Zugluft oder Trockenstress; braune Spitzen = Salz.")
        .with_toxicity(Toxicity::MildlyToxic),

    grow("dipladenia", "Dipladenia", "Mandevilla sanderi", &["Mandevilla", "Dipladenia", "Brasilianischer Jasmin"], GrowthForm::Woody)
        .with_light(LightLevel::Bright)
        .with_interval(4)
        .with_amount(300)
        .with_factors(0.85, 1.6)
        .with_fert(Some(21))
        .with_toxicity(Toxicity::MildlyToxic),
    grow("pelargonium", "Geranie", "Pelargonium zonale", &["Pelargonium", "Zonal Geranium", "Geranie"], GrowthForm::Flowering)
        .with_light(LightLevel::Direct)
        .with_interval(4)
        .with_amount(200)
        .with_factors(0.85, 1.5)
        .with_fert(Some(14))
        .with_toxicity(Toxicity::MildlyToxic),
    grow("fuchsia", "Fuchsie", "Fuchsia hybrida", &["Fuchsia", "Lady's Eardrops", "Fuchsie"], GrowthForm::Flowering)
        .with_light(LightLevel::Bright)
        .with_interval(4)
        .with_amount(200)
        .with_factors(0.85, 1.5)
        .with_fert(Some(14))
        .with_water(WaterQuality::Tap)
        .with_notes("Hell-indirekt bis halbschattig, vor heißer Mittagssonne schützen. Gleichmäßig feucht halten, obere 1-2 cm antrocknen lassen, keine Staunässe; kühler Standort hilft gegen Knospenabfall. Verblühtes regelmäßig entfernen. Während der Blüte alle 1-2 Wochen schwach düngen. Umtopfen: alle 1-2 Jahre im Frühjahr, eine Nummer größer, lockere humose Erde.")
        .with_signs("Knospenabfall = Hitze, Trockenheit oder Standortwechsel; gelbe Blätter = Staunässe; braune Ränder = Sonnenbrand oder trockene Luft; blasse Blätter und keine Blüten = zu wenig Licht.")
        .with_toxicity(Toxicity::NonToxic),

    grow("petunia", "Petunie", "Petunia x hybrida", &["Petunia", "Garden Petunia", "Petunie"], GrowthForm::Flowering)
        .with_light(LightLevel::Direct)
        .with_interval(3)
        .with_amount(200)
        .with_factors(0.85, 1.4)
        .with_fert(Some(14)),
    grow("hydrangea", "Hortensie", "Hydrangea macrophylla", &["Hydrangea", "Bigleaf Hydrangea", "Hortensie"], GrowthForm::Flowering)
        .with_light(LightLevel::Bright)
        .with_interval(3)
        .with_amount(300)
        .with_factors(0.85, 1.4)
        .with_fert(Some(21))
        .with_toxicity(Toxicity::Toxic),
    grow("azalea", "Zimmerazalee", "Rhododendron simsii", &["Azalea", "Indoor Azalea", "Zimmerazalee"], GrowthForm::Woody)
        .with_light(LightLevel::Bright)
        .with_interval(4)
        .with_amount(200)
        .with_factors(0.85, 1.4)
        .with_fert(Some(21))
        .with_water(WaterQuality::Filtered)
        .with_notes("Hell-indirekt bis hell, kühl und luftig, keine pralle Mittagssonne. Saure, gleichmäßig feuchte, luftige Erde; nie ganz austrocknen lassen, keine Staunässe. Kalkempfindlich: Regenwasser oder gefiltertes Wasser verwenden. Hohe Luftfeuchte hilft. Während der Blüte alle 2-3 Wochen sauren Dünger, danach pausieren. Für Haustiere giftig. Umtopfen: nach der Blüte im Frühjahr in saure Rhododendron-Erde, Wurzelballen heil lassen.")
        .with_signs("Knospen- oder Blattfall = Trockenheit, Hitze oder Zugluft; gelbe Blätter mit grünen Adern = Kalkmangel; braune Spitzen = trockene Luft; welke Blätter bei nasser Erde = Wurzelfäule.")
        .with_toxicity(Toxicity::Toxic),

    grow("clivia", "Riemenblatt", "Clivia miniata", &["Clivia", "Bush Lily", "Riemenblatt"], GrowthForm::Flowering)
        .with_light(LightLevel::Indirect)
        .with_interval(7)
        .with_amount(250)
        .with_factors(0.85, 1.6)
        .with_fert(Some(30))
        .with_water(WaterQuality::Tap)
        .with_notes("Hell-indirekt bis halbschattig, verträgt wenig Licht, keine direkte Sonne. Obere 2-3 cm antrocknen lassen, dann gründlich gießen; im Herbst/Winter kühler (ca. 10-15 °C) und trockener halten, damit sich Blütenknospen bilden. Zu viel Wasser im Winter verhindert die Blüte. Im Frühjahr/Sommer alle 4-6 Wochen schwach düngen. Für Haustiere giftig. Umtopfen: nur alle 3-4 Jahre im Frühjahr, eine Nummer größer, lockere Erde; blüht besser in engen Töpfen.")
        .with_signs("Gelbe, matschige Blätter = Staunässe; braune Blattspitzen = trockene Luft oder Salz; keine Blüten = Winter zu warm oder zu nass; eingerollte Blätter = Durst.")
        .with_toxicity(Toxicity::Toxic),

    grow("sinningia", "Gloxinia", "Sinningia speciosa", &["Gloxinia", "Florist's Gloxinia", "Gloxinia"], GrowthForm::Flowering)
        .with_light(LightLevel::Bright)
        .with_interval(4)
        .with_amount(180)
        .with_factors(0.85, 1.6)
        .with_fert(Some(14))
        .with_water(WaterQuality::Filtered),
    grow("rosa", "Zimmerrose", "Rosa hybrida", &["Indoor Rose", "Miniature Rose", "Zimmerrose"], GrowthForm::Woody)
        .with_light(LightLevel::Direct)
        .with_interval(3)
        .with_amount(250)
        .with_factors(0.85, 1.6)
        .with_fert(Some(14)),
    grow("oleander", "Oleander", "Nerium oleander", &["Oleander", "Rose Laurel", "Oleander"], GrowthForm::Woody)
        .with_light(LightLevel::Direct)
        .with_interval(5)
        .with_amount(350)
        .with_factors(0.8, 1.8)
        .with_fert(Some(21))
        .with_toxicity(Toxicity::Toxic),
    grow("schefflera-actinophylla", "Große Strahlenaralie", "Schefflera actinophylla", &["Umbrella Tree", "Octopus Tree", "Schefflera actinophylla"], GrowthForm::Woody)
        .with_light(LightLevel::Bright)
        .with_interval(7)
        .with_amount(350)
        .with_factors(0.85, 1.8)
        .with_fert(Some(30))
        .with_toxicity(Toxicity::MildlyToxic),
    grow("ficus-microcarpa", "Lorbeerfeige", "Ficus microcarpa", &["Ginseng Ficus", "Indian Laurel", "Ficus microcarpa"], GrowthForm::Woody)
        .with_light(LightLevel::Bright)
        .with_interval(7)
        .with_amount(350)
        .with_factors(0.85, 1.8)
        .with_fert(Some(30))
        .with_notes("Hell bis hell-indirekt, vor Zugluft und Kälte schützen. Obere 2-3 cm antrocknen lassen, dann gründlich gießen; im Winter seltener. Verträgt Rückschnitt gut, Blätter gelegentlich abwischen. Im Sommer alle 3-4 Wochen schwach düngen. Milchsaft reizt Haut und ist für Haustiere giftig. Umtopfen: alle 2 Jahre im Frühjahr, eine Nummer größer, schwere lockere Erde.")
        .with_signs("Gelbe Blätter bei nasser Erde = zu viel Wasser; Blattabwurf = Zugluft, Kälte oder Standortwechsel; eingerollte Blätter = Durst; kahle Triebe = zu wenig Licht.")
        .with_toxicity(Toxicity::MildlyToxic),
    grow("lavendel", "Lavendel", "Lavandula angustifolia", &["Lavender", "Echter Lavendel", "Lavendel"], GrowthForm::Herb)
        .with_light(LightLevel::Direct)
        .with_interval(7)
        .with_amount(200)
        .with_factors(0.8, 1.8)
        .with_fert(Some(60))
        .with_toxicity(Toxicity::MildlyToxic),
    grow("echinacea-purpurea", "Roter Sonnenhut", "Echinacea purpurea", &["Purple Coneflower", "Echinacea", "Roter Sonnenhut"], GrowthForm::Flowering)
        .with_light(LightLevel::Direct)
        .with_interval(4)
        .with_amount(250)
        .with_factors(0.85, 1.6)
        .with_fert(Some(30)),
    grow("calendula", "Ringelblume", "Calendula officinalis", &["Pot Marigold", "Calendula", "Ringelblume"], GrowthForm::Flowering)
        .with_light(LightLevel::Direct)
        .with_interval(3)
        .with_amount(200)
        .with_factors(0.85, 1.5)
        .with_fert(Some(21)),
    grow("aloysia-citrodora", "Zitronenverbene", "Aloysia citrodora", &["Lemon Verbena", "Lippia citriodora", "Zitronenverbene"], GrowthForm::Herb)
        .with_light(LightLevel::Direct)
        .with_interval(4)
        .with_amount(250)
        .with_factors(0.85, 1.6)
        .with_fert(Some(30)),
    grow("cymbopogon-citratus", "Zitronengras", "Cymbopogon citratus", &["Lemongrass", "Lemon Grass", "Zitronengras"], GrowthForm::Herb)
        .with_light(LightLevel::Direct)
        .with_interval(3)
        .with_amount(250)
        .with_factors(0.85, 1.5)
        .with_fert(Some(21)),
    grow("fragaria", "Erdbeere", "Fragaria x ananassa", &["Garden Strawberry", "Strawberry", "Erdbeere"], GrowthForm::Vegetable)
        .with_light(LightLevel::Direct)
        .with_interval(3)
        .with_amount(250)
        .with_factors(0.85, 1.5)
        .with_fert(Some(14)),
    grow("olea-europaea", "Olivenbaum", "Olea europaea", &["Olive Tree", "European Olive", "Olivenbaum"], GrowthForm::Woody)
        .with_light(LightLevel::Direct)
        .with_interval(9)
        .with_amount(300)
        .with_factors(0.8, 1.8)
        .with_fert(Some(30)),
    grow("laurus-nobilis", "Lorbeer", "Laurus nobilis", &["Bay Laurel", "Sweet Bay", "Lorbeer"], GrowthForm::Woody)
        .with_light(LightLevel::Bright)
        .with_interval(8)
        .with_amount(300)
        .with_factors(0.85, 1.8)
        .with_fert(Some(30))
        .with_toxicity(Toxicity::MildlyToxic),
];

pub fn find(key: &str) -> Option<&'static SpeciesCare> {
    CATALOG.iter().find(|entry| entry.key == key)
}

/// Multiplier for one of the four seasons. Spring/autumn are derived as the
/// midpoint between neutral (1.0) and the researched summer/winter extreme —
/// a documented derivation, not a guessed value.
pub fn season_multiplier(care: &SpeciesCare, season: Season) -> f64 {
    match season {
        Season::Spring => (1.0 + care.summer_multiplier) / 2.0,
        Season::Summer => care.summer_multiplier,
        Season::Autumn => (1.0 + care.winter_multiplier) / 2.0,
        Season::Winter => care.winter_multiplier,
    }
}

/// The plant's own seasonal profile: four explicit multipliers (previously the
/// catalogue only stored summer/winter). Each plant stores its own copy, so a
/// user override never changes other plants.
pub fn full_seasonal_factors(care: &SpeciesCare) -> Vec<SeasonalFactor> {
    [
        Season::Spring,
        Season::Summer,
        Season::Autumn,
        Season::Winter,
    ]
    .into_iter()
    .map(|season| SeasonalFactor {
        season,
        interval_multiplier: season_multiplier(care, season),
    })
    .collect()
}

// --- Outdoor profile -------------------------------------------------------
//
// Draußen gießt man im Sommer öfter (Sonne, Wind, mehr Verdunstung) und im
// Winter deutlich seltener: frostharte Arten ruhen, die Tage sind kurz, und
// nasse kalte Erde schadet mehr als Trockenheit. Die Faktoren sind bewusste,
// dokumentierte Gartenbau-Faustregeln (siehe docs/PLANT_CARE_RESEARCH.md),
// keine Messwerte — und wie alle Pflegewerte pro Pflanze überschreibbar.

/// Draußen im Sommer: mehr Verdunstung.
pub const OUTDOOR_SUMMER_FACTOR: f64 = 0.85;
/// Draußen im Frühjahr/Herbst: etwas mehr als drinnen.
pub const OUTDOOR_SHOULDER_FACTOR: f64 = 0.95;
/// Ganzjährig draußen: Winterruhe, viel längeres Intervall.
pub const OUTDOOR_WINTER_REST: f64 = 2.20;
/// Draußen in voller Sonne: Topf und Blätter verdunsten mehr.
pub const OUTDOOR_SUN_FACTOR: f64 = 0.90;
/// Draußen hell, aber ohne pralle Mittagssonne (Bezugswert).
pub const OUTDOOR_BRIGHT_FACTOR: f64 = 1.00;
/// Draußen im Halbschatten: der Boden bleibt länger feucht.
pub const OUTDOOR_PARTIAL_SHADE_FACTOR: f64 = 1.10;
/// Draußen im Schatten: kaum Sonnenwärme am Topf.
pub const OUTDOOR_SHADE_FACTOR: f64 = 1.20;
/// Drinnen im Winter geheizt: trockene Heizungsluft, kürzeres Intervall.
pub const INDOOR_HEATED_WINTER_FACTOR: f64 = 0.85;

/// Per-plant climate profile: where the plant stands, how much light it gets
/// and whether it spends the cold season in a heated room. Everything in here
/// is stored on the plant; only country, month and the USDA zone come from the
/// device settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PlantClimate {
    /// Standort (drinnen / saisonal draußen / ganzjährig draußen).
    #[serde(default)]
    pub location: PlantLocation,
    /// Licht am Standort. Drinnen nur Info, draußen ein Gießfaktor.
    #[serde(default)]
    pub light: LightLevel,
    /// Im Winter geheizt (drinnen bzw. saisonal draußen im Winter).
    #[serde(default)]
    pub heated_in_winter: bool,
}

impl PlantClimate {
    pub fn new(location: PlantLocation, light: LightLevel, heated_in_winter: bool) -> Self {
        Self {
            location,
            light,
            heated_in_winter,
        }
    }

    /// Profile of a stored plant, normalized: year-round outdoor plants are
    /// never "heated in winter" (they stay outside).
    pub fn from_plant(plant: &Plant) -> Self {
        Self {
            location: plant.location,
            light: plant.light,
            heated_in_winter: plant.winter_heating_applies(),
        }
    }

    /// Whether the plant is actually standing outdoors during `season`.
    /// A seasonal plant spends the winter inside, so the indoor rules apply.
    pub fn is_outdoors_in(self, season: Season) -> bool {
        match self.location {
            PlantLocation::Indoor => false,
            PlantLocation::OutdoorYearRound => true,
            PlantLocation::OutdoorSeasonal => season != Season::Winter,
        }
    }
}

/// How much light changes evaporation **outdoors** (indoors the room keeps
/// the light value purely informational). Sun dries the pot faster, shade
/// keeps it wet longer.
pub fn light_factor_for(light: LightLevel) -> f64 {
    match light {
        LightLevel::Direct => OUTDOOR_SUN_FACTOR,
        LightLevel::Bright => OUTDOOR_BRIGHT_FACTOR,
        LightLevel::Indirect => OUTDOOR_PARTIAL_SHADE_FACTOR,
        LightLevel::Low => OUTDOOR_SHADE_FACTOR,
    }
}

/// Seasonal multiplier for one species **with the plant's profile**: indoor
/// keeps the catalogue profile (shorter in winter when the room is heated),
/// outdoor adds evaporation/rest and the light factor for the seasons the
/// plant really spends outside.
pub fn season_multiplier_for(care: &SpeciesCare, season: Season, profile: PlantClimate) -> f64 {
    let indoor = season_multiplier(care, season);
    let factor = if profile.is_outdoors_in(season) {
        let weather = match season {
            Season::Summer => OUTDOOR_SUMMER_FACTOR,
            Season::Spring | Season::Autumn => OUTDOOR_SHOULDER_FACTOR,
            // Only year-round outdoor plants reach the winter branch.
            Season::Winter => OUTDOOR_WINTER_REST,
        };
        weather * light_factor_for(profile.light)
    } else if season == Season::Winter && profile.heated_in_winter {
        // Heated room in the cold season: dry air dries the soil faster.
        INDOOR_HEATED_WINTER_FACTOR
    } else {
        1.0
    };
    (indoor * factor).clamp(0.2, 6.0)
}

/// Four multipliers for a plant's profile; stored on the plant itself.
pub fn seasonal_factors_for(care: &SpeciesCare, profile: PlantClimate) -> Vec<SeasonalFactor> {
    [
        Season::Spring,
        Season::Summer,
        Season::Autumn,
        Season::Winter,
    ]
    .into_iter()
    .map(|season| SeasonalFactor {
        season,
        interval_multiplier: season_multiplier_for(care, season, profile),
    })
    .collect()
}

/// UI language for catalogue presentation. German is the canonical source of
/// truth for care data; the other languages are translation layers only.
/// Unknown codes fall back to German, so an unsupported device language
/// never shows half-translated content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    De,
    En,
    Fr,
    Es,
    /// Simplified Chinese; all `zh-*` locales resolve here.
    Zh,
    /// Tagalog / Filipino (`tl` and `fil`).
    Tl,
    /// Android UI is translated, but the catalogue has no translation yet:
    /// `localized()` falls back to English. The inner code is the BCP-47 tag
    /// reported back by `configureLanguage`.
    UiOnly(&'static str),
}

impl Language {
    /// Accepts the BCP-47-ish codes Android reports ("de", "en-US",
    /// "zh-Hans", "fil-PH", "pt-BR", ...). Region/script suffixes are
    /// stripped; an explicit `pt-BR` keeps its full tag.
    pub fn from_code(code: &str) -> Self {
        let normalized = code.trim().to_ascii_lowercase();
        if normalized == "pt-br" || normalized == "pt_br" {
            return Self::UiOnly("pt-BR");
        }
        let primary = normalized.split(['-', '_']).next().unwrap_or("");
        match primary {
            "en" | "eng" => Self::En,
            "fr" | "fra" | "fre" => Self::Fr,
            "es" | "spa" => Self::Es,
            "zh" | "zho" | "chi" => Self::Zh,
            "tl" | "tgl" | "fil" => Self::Tl,
            // UI-only languages: translated Android UI, English catalogue.
            "it" => Self::UiOnly("it"),
            "nl" => Self::UiOnly("nl"),
            "pt" => Self::UiOnly("pt"),
            "sv" => Self::UiOnly("sv"),
            "ru" => Self::UiOnly("ru"),
            "pl" => Self::UiOnly("pl"),
            "uk" => Self::UiOnly("uk"),
            "cs" => Self::UiOnly("cs"),
            "tr" => Self::UiOnly("tr"),
            "ja" => Self::UiOnly("ja"),
            "ko" => Self::UiOnly("ko"),
            "ar" => Self::UiOnly("ar"),
            "hi" => Self::UiOnly("hi"),
            "id" => Self::UiOnly("id"),
            "vi" => Self::UiOnly("vi"),
            _ => Self::De,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::De => "de",
            Self::En => "en",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::Zh => "zh",
            Self::Tl => "tl",
            Self::UiOnly(code) => code,
        }
    }

    /// Languages with a fully translated catalogue (used by the FFI).
    pub const SUPPORTED: &'static [&'static str] = &["de", "en", "fr", "es", "zh", "tl"];

    /// Languages with translated Android UI only; the catalogue falls back to
    /// English. Kept separate so the FFI response stays honest.
    pub const UI_ONLY: &'static [&'static str] = &[
        "it", "nl", "pt", "pt-BR", "sv", "ru", "pl", "uk", "cs", "tr", "ja", "ko", "ar", "hi",
        "id", "vi",
    ];
}

/// A language-specific view of a catalogue entry. Only **text** is swapped:
/// all care values (intervals, amounts, factors, water quality, light) stay
/// identical in every language — the DB schema and the CLI are unaffected.
#[derive(Debug, Clone, Copy)]
pub struct LocalizedCare<'a> {
    pub key: &'a str,
    pub display_name: &'a str,
    pub botanical_name: &'a str,
    pub aliases: &'a [&'a str],
    pub care_notes: &'a str,
    pub health_signs: &'a str,
    pub toxicity: Toxicity,
    pub toxicity_label: &'static str,
    pub toxicity_note: &'static str,
}

/// Growth form for any of the 201 keys. Every `en.rs` entry carries its form;
/// the 26 originally researched struct entries are mapped in `forms.rs`.
fn growth_form(key: &str) -> Option<GrowthForm> {
    en::find(key).and_then(|entry| entry.form).or_else(|| {
        forms::RESEARCHED_FORMS
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, form)| *form)
    })
}

/// Species-specific care prose for the four fully translated tier-2
/// languages. Missing rows fall back to the shared growth-form text.
fn species_text(key: &str, language: Language) -> Option<(&'static str, &'static str)> {
    match language {
        Language::Fr => species_fr::find(key),
        Language::Es => species_es::find(key),
        Language::Zh => species_zh::find(key),
        Language::Tl => species_tl::find(key),
        _ => None,
    }
}

/// Resolve the presentation text for a species.
///
/// - `De`: researched German source.
/// - `En` (+ `UiOnly`): full per-species English prose from `en.rs`.
/// - `Fr`/`Es`/`Zh`/`Tl`: localized names, species-specific prose for the
///   26 researched + 12 special species (`species_*.rs`) and translated
///   growth-form prose for the remaining entries (`tier2.rs`).
///
/// A missing row always falls back to German rather than to empty strings.
pub fn localized(care: &'static SpeciesCare, language: Language) -> LocalizedCare<'static> {
    let german = LocalizedCare {
        key: care.key,
        display_name: care.display_name,
        botanical_name: care.botanical_name,
        aliases: care.aliases,
        care_notes: care.care_notes,
        health_signs: care.health_signs,
        toxicity: care.toxicity,
        toxicity_label: toxicity_label(care.toxicity, Language::De),
        toxicity_note: toxicity_note(care.toxicity, Language::De),
    };
    match language {
        Language::De => german,
        Language::En | Language::UiOnly(_) => {
            let entry = match en::find(care.key) {
                Some(entry) => entry,
                None => return german,
            };
            let fallback = entry.form.map(en::form_text);
            LocalizedCare {
                key: care.key,
                display_name: entry.name,
                botanical_name: care.botanical_name,
                aliases: entry.aliases,
                care_notes: entry
                    .notes
                    .or_else(|| fallback.map(|(notes, _)| notes))
                    .unwrap_or(care.care_notes),
                health_signs: entry
                    .signs
                    .or_else(|| fallback.map(|(_, signs)| signs))
                    .unwrap_or(care.health_signs),
                toxicity: care.toxicity,
                toxicity_label: toxicity_label(care.toxicity, Language::En),
                toxicity_note: toxicity_note(care.toxicity, Language::En),
            }
        }
        Language::Fr | Language::Es | Language::Zh | Language::Tl => {
            let display_name = tier2::name(care.key, language).unwrap_or(care.botanical_name);
            let (form_notes, form_signs) = growth_form(care.key)
                .map(|form| tier2::form_text(form, language))
                .filter(|(notes, signs)| !notes.is_empty() && !signs.is_empty())
                .unwrap_or((care.care_notes, care.health_signs));
            let (species_notes, species_signs) =
                species_text(care.key, language).unwrap_or(("", ""));
            LocalizedCare {
                key: care.key,
                display_name,
                botanical_name: care.botanical_name,
                // Latin/English aliases are language-neutral enough for the
                // JSON API; the UI displays only display_name + botanical_name.
                aliases: en::find(care.key)
                    .map(|entry| entry.aliases)
                    .unwrap_or(care.aliases),
                care_notes: if species_notes.is_empty() {
                    form_notes
                } else {
                    species_notes
                },
                health_signs: if species_signs.is_empty() {
                    form_signs
                } else {
                    species_signs
                },
                toxicity: care.toxicity,
                toxicity_label: toxicity_label(care.toxicity, language),
                toxicity_note: toxicity_note(care.toxicity, language),
            }
        }
    }
}

/// Prefix/substring suggestions over the display name, botanical name and
/// aliases (case-insensitive). Used for the "add plant" autocomplete.
/// Every non-German locale also matches the researched German and English
/// names, so switching language never loses a familiar search term.
pub fn suggest_in(query: &str, language: Language) -> Vec<&'static SpeciesCare> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return CATALOG.iter().collect();
    }
    let mut matches: Vec<(&'static SpeciesCare, u8)> = CATALOG
        .iter()
        .filter_map(|care| {
            let text = localized(care, language);
            let mut names = vec![text.display_name, care.botanical_name, care.key];
            names.extend_from_slice(text.aliases);
            if language != Language::De {
                names.push(care.display_name);
                names.extend_from_slice(care.aliases);
                if let Some(entry) = en::find(care.key) {
                    names.push(entry.name);
                    names.extend_from_slice(entry.aliases);
                }
            }
            if names
                .iter()
                .any(|name| name.to_lowercase().contains(&needle))
            {
                let rank = if text.display_name.to_lowercase().starts_with(&needle) {
                    0
                } else {
                    1
                };
                Some((care, rank))
            } else {
                None
            }
        })
        .collect();
    matches.sort_by_key(|(_, rank)| *rank);
    matches.into_iter().map(|(care, _)| care).collect()
}

/// German (default) suggestions — CLI and existing callers stay German.
pub fn suggest(query: &str) -> Vec<&'static SpeciesCare> {
    suggest_in(query, Language::De)
}

/// Country/climate context. Country is an ISO 3166-1 alpha-2 code supplied by
/// the platform locale (no GPS permission needed), month is 1-12.
///
/// The profile depends on **where the plant stands**: indoor rooms have a
/// narrow temperature band (~19–26 °C) that barely follows the country, while
/// outdoor plants get the country's seasonal swing (`profile.location`). In an
/// air-conditioned room the summer peak disappears entirely; heated rooms dry
/// out faster in winter, and outdoor light changes evaporation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Climate {
    pub country: String,
    pub month: u32,
    #[serde(default)]
    pub air_conditioned: bool,
    /// Standort, Licht und Heizung der Pflanze.
    #[serde(default)]
    pub profile: PlantClimate,
}

const SOUTHERN: &[&str] = &[
    "AU", "NZ", "ZA", "AR", "CL", "UY", "PY", "BO", "PE", "EC", "BR", "NA", "BW", "ZW", "ZM", "MZ",
    "AO", "FJ", "PG", "LS", "SZ", "MG",
];
const TROPICAL: &[&str] = &[
    "ID", "MY", "SG", "PH", "TH", "VN", "KH", "LA", "MM", "LK", "IN", "NG", "GH", "CI", "SN", "CM",
    "UG", "TZ", "KE", "CO", "VE", "GY", "SR", "PA", "CR", "NI", "HN", "GT", "BZ", "JM", "CU", "DO",
    "HT", "PR", "TT", "BD", "NP", "BT",
];
const ARID: &[&str] = &[
    "AE", "SA", "QA", "KW", "BH", "OM", "JO", "IL", "EG", "MA", "TN", "DZ", "LY", "IR", "IQ", "PK",
    "KZ", "UZ", "TM", "MN", "AZ", "AF", "SD", "YE", "SY",
];

impl Climate {
    pub fn new(country: impl Into<String>, month: u32) -> Self {
        Self {
            country: country.into().to_uppercase(),
            month: month.clamp(1, 12),
            air_conditioned: false,
            profile: PlantClimate::default(),
        }
    }

    /// Climate for a room with air conditioning (constant temperature).
    pub fn with_air_conditioning(
        country: impl Into<String>,
        month: u32,
        air_conditioned: bool,
    ) -> Self {
        Self {
            country: country.into().to_uppercase(),
            month: month.clamp(1, 12),
            air_conditioned,
            profile: PlantClimate::default(),
        }
    }

    /// Profile for one plant's own climate fields; the single constructor the
    /// app and the store should use.
    pub fn for_plant(
        country: impl Into<String>,
        month: u32,
        profile: PlantClimate,
        air_conditioned: bool,
    ) -> Self {
        Self {
            country: country.into().to_uppercase(),
            month: month.clamp(1, 12),
            // Air conditioning is a room property; outdoors it means nothing.
            air_conditioned: air_conditioned && !profile.location.is_outdoor(),
            profile,
        }
    }

    pub fn hemisphere(&self) -> Hemisphere {
        if SOUTHERN.contains(&self.country.as_str()) {
            Hemisphere::South
        } else {
            Hemisphere::North
        }
    }

    pub fn band(&self) -> ClimateBand {
        if TROPICAL.contains(&self.country.as_str()) {
            ClimateBand::Tropical
        } else if ARID.contains(&self.country.as_str()) {
            ClimateBand::Arid
        } else {
            ClimateBand::Temperate
        }
    }

    /// Season in the local hemisphere.
    pub fn season(&self) -> Season {
        Season::for_month_in(self.month, self.hemisphere())
    }

    /// How strongly heat shortens the interval.
    ///
    /// Indoors the temperature stays in a narrow band (~19–26 °C) regardless of
    /// the country, so the peak is small; an air-conditioned room removes it
    /// entirely. Outdoors the country's climate band applies in full, and a
    /// plant that is only outside for the season keeps the indoor profile
    /// during the winter months.
    pub fn heat_amplitude(&self) -> f64 {
        self.heat_amplitude_at(self.month)
    }

    fn heat_amplitude_at(&self, month: u32) -> f64 {
        // Seasonal plants stand inside during their cold season.
        let outdoors_now = self.profile.is_outdoors_in(self.season_at(month));
        if !outdoors_now {
            // Indoor rooms stay in a narrow band (~19–26 °C): about half the
            // temperate outdoor swing, zero with air conditioning.
            return if self.air_conditioned { 0.0 } else { 0.15 };
        }
        match self.band() {
            ClimateBand::Temperate => 0.30,
            ClimateBand::Arid => 0.35,
            ClimateBand::Tropical => 0.10,
        }
    }

    /// 0.0 (cool) .. 1.0 (hot). Peaks in the local summer.
    pub fn heat_index(&self) -> f64 {
        self.heat_index_at(self.month)
    }

    /// Hot weather shortens the interval (water more often).
    pub fn heat_factor(&self) -> f64 {
        1.0 - self.heat_amplitude() * self.heat_index()
    }

    pub fn season_at(&self, month: u32) -> Season {
        Season::for_month_in(month, self.hemisphere())
    }

    fn heat_at(&self, month: u32) -> f64 {
        1.0 - self.heat_amplitude_at(month) * self.heat_index_at(month)
    }

    /// Interval for the current country + month, including all four seasons
    /// and heat (catalogue recommendation).
    pub fn effective_interval(&self, care: &SpeciesCare) -> u32 {
        self.effective_interval_at(care, self.month)
    }

    pub fn effective_interval_at(&self, care: &SpeciesCare, month: u32) -> u32 {
        let factor = season_multiplier_for(care, self.season_at(month), self.profile);
        let days = care.watering_interval_days as f64 * factor * self.heat_at(month);
        days.round().max(1.0) as u32
    }

    /// Representative month of a season in the local hemisphere.
    fn representative_month(&self, season: Season) -> u32 {
        let north = match season {
            Season::Spring => 4,
            Season::Summer => 7,
            Season::Autumn => 10,
            Season::Winter => 1,
        };
        match self.hemisphere() {
            Hemisphere::North => north,
            Hemisphere::South => ((north + 5) % 12) + 1,
        }
    }

    /// One value per season for the UI ("seasonal profile").
    pub fn season_days(&self, care: &SpeciesCare, season: Season) -> u32 {
        self.effective_interval_at(care, self.representative_month(season))
    }

    /// Effective interval for **one plant's own schedule** in a given month.
    /// Plants without a stored base (legacy data) keep their flat interval.
    pub fn effective_days(&self, schedule: &WateringSchedule, month: u32) -> u32 {
        let Some(base) = schedule.base_interval_days else {
            return schedule.interval_days;
        };
        let factor = schedule
            .seasonal_factors
            .iter()
            .find(|item| item.season == self.season_at(month))
            .map(|item| item.interval_multiplier)
            .unwrap_or(1.0);
        let days = base as f64 * factor * self.heat_at(month);
        days.round().max(1.0) as u32
    }

    fn heat_index_at(&self, month: u32) -> f64 {
        let peak = match self.hemisphere() {
            Hemisphere::North => 7.0,
            Hemisphere::South => 1.0,
        };
        let amplitude = match self.band() {
            ClimateBand::Temperate => 1.0,
            ClimateBand::Arid => 1.15,
            ClimateBand::Tropical => 0.25,
        };
        let wave = 0.5 + 0.5 * ((month as f64 - peak) * std::f64::consts::PI / 6.0).cos();
        (wave * amplitude).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_covers_all_species() {
        assert_eq!(CATALOG.len(), 201);
        assert!(find("sansevieria").is_some());
        assert!(find("calathea").is_some());
        assert!(find("orchid").is_some());
        assert!(find("unknown").is_none());

        // Must-have species from the specification.
        for key in [
            "calamondin",
            "venus-flytrap",
            "zz-plant",
            "pothos",
            "echeveria",
            "basilikum",
            "minze",
            "speisezwiebel",
            "sansevieria",
            "begonia",
            "sternwurz",
            "bergaster",
        ] {
            assert!(find(key).is_some(), "missing must-have species: {key}");
        }

        // Keys must be unique.
        let mut keys: Vec<&str> = CATALOG.iter().map(|entry| entry.key).collect();
        keys.sort_unstable();
        let before = keys.len();
        keys.dedup();
        assert_eq!(keys.len(), before, "duplicate species keys");

        // Every entry must be complete and contain repotting guidance in the
        // care notes (no separate reminder feature).
        for care in CATALOG {
            assert!(!care.key.is_empty());
            assert!(!care.display_name.is_empty());
            assert!(!care.aliases.is_empty(), "{} needs aliases", care.key);
            assert!(care.watering_interval_days >= 1);
            assert!(care.amount_ml > 0);
            assert!(care.summer_multiplier > 0.0 && care.winter_multiplier > 0.0);
            assert!(!care.care_notes.is_empty());
            assert!(!care.health_signs.is_empty());
            assert!(
                care.care_notes.contains("Umtopfen"),
                "{} needs a repotting hint in care_notes",
                care.key
            );
        }
    }

    #[test]
    fn toxicity_is_assigned_and_localized_for_every_species() {
        for care in CATALOG {
            for language in [
                Language::De,
                Language::En,
                Language::Fr,
                Language::Es,
                Language::Zh,
                Language::Tl,
            ] {
                let text = localized(care, language);
                assert_eq!(text.toxicity, care.toxicity, "{}", care.key);
                assert!(!text.toxicity_label.trim().is_empty(), "{}", care.key);
                assert!(!text.toxicity_note.trim().is_empty(), "{}", care.key);
            }
        }
        assert_eq!(find("monstera").unwrap().toxicity, Toxicity::Toxic);
        assert_eq!(find("sansevieria").unwrap().toxicity, Toxicity::MildlyToxic);
        assert_eq!(find("spider-plant").unwrap().toxicity, Toxicity::NonToxic);
        assert_eq!(
            find("phlebodium-aureum").unwrap().toxicity,
            Toxicity::NonToxic
        );
        assert_eq!(find("oleander").unwrap().toxicity, Toxicity::Toxic);
        assert_eq!(Toxicity::parse("toxic"), Some(Toxicity::Toxic));
        assert_eq!(Toxicity::parse("ungiftig"), Some(Toxicity::NonToxic));
        assert_ne!(
            toxicity_label(Toxicity::Toxic, Language::De),
            toxicity_label(Toxicity::Toxic, Language::En)
        );
    }

    #[test]
    fn suggestions_include_aliases() {
        let results = suggest("bogen");
        assert!(results.iter().any(|care| care.key == "sansevieria"));
        assert!(suggest("snake").iter().any(|c| c.key == "sansevieria"));
        assert!(suggest("orchidee").iter().any(|c| c.key == "orchid"));
        assert!(suggest("ufo").iter().any(|c| c.key == "pilea"));
        assert_eq!(suggest("").len(), 201);
    }

    #[test]
    fn southern_hemisphere_inverts_seasons() {
        let de = Climate::new("DE", 1);
        let au = Climate::new("AU", 1);
        assert_eq!(de.season(), Season::Winter);
        assert_eq!(au.season(), Season::Summer);
        assert!(
            au.effective_interval(find("monstera").unwrap())
                < de.effective_interval(find("monstera").unwrap())
        );
    }

    #[test]
    fn heat_increases_watering_frequency() {
        let de = Climate::new("DE", 1);
        let winter = de.effective_interval(find("monstera").unwrap());
        let summer = de.effective_interval_at(find("monstera").unwrap(), 7);
        assert!(summer < winter, "hot months need shorter intervals");
    }

    #[test]
    fn four_season_profiles_are_per_plant_and_month_aware() {
        let care = find("monstera").unwrap();
        let factors = full_seasonal_factors(care);
        assert_eq!(factors.len(), 4);
        assert_eq!(factors[0].season, Season::Spring);
        assert_eq!(factors[3].season, Season::Winter);
        assert!(
            factors[0].interval_multiplier > factors[1].interval_multiplier,
            "spring should be a milder version of summer"
        );
        assert!(
            factors[2].interval_multiplier < factors[3].interval_multiplier,
            "autumn should be a milder version of winter"
        );

        let mut schedule = WateringSchedule {
            interval_days: care.watering_interval_days,
            base_interval_days: Some(care.watering_interval_days),
            seasonal_factors: full_seasonal_factors(care),
            ..WateringSchedule::default()
        };
        let de = Climate::new("DE", 12);
        let winter = de.effective_days(&schedule, 12);
        let summer = de.effective_days(&schedule, 7);
        assert!(summer < winter, "summer needs a shorter interval");

        // Country change (northern winter -> southern summer).
        let au = Climate::new("AU", 1);
        assert_eq!(au.season_at(1), Season::Summer);
        assert!(au.effective_days(&schedule, 1) < de.effective_days(&schedule, 1));

        // A per-plant override changes only this plant's base.
        schedule.base_interval_days = Some(14);
        assert!(de.effective_days(&schedule, 12) > winter);
    }

    #[test]
    fn season_days_covers_all_seasons() {
        let care = find("monstera").unwrap();
        let de = Climate::new("DE", 6);
        let days = [
            de.season_days(care, Season::Spring),
            de.season_days(care, Season::Summer),
            de.season_days(care, Season::Autumn),
            de.season_days(care, Season::Winter),
        ];
        assert!(days.iter().all(|value| *value >= 1));
        assert!(days[1] < days[3], "summer < winter");
    }

    #[test]
    fn fluoride_sensitive_species_are_marked() {
        for key in ["sansevieria", "spider-plant", "peace-lily"] {
            assert_eq!(find(key).unwrap().water_quality, WaterQuality::Distilled);
        }
        assert_eq!(find("monstera").unwrap().water_quality, WaterQuality::Tap);
    }

    #[test]
    fn language_codes_are_parsed_and_unknowns_fall_back() {
        assert_eq!(Language::default(), Language::De);
        assert_eq!(Language::SUPPORTED.len(), 6);
        assert_eq!(Language::UI_ONLY.len(), 16);
        for (code, expected) in [
            ("de", Language::De),
            ("de-DE", Language::De),
            ("en", Language::En),
            ("en-US", Language::En),
            ("en-GB", Language::En),
            ("fr", Language::Fr),
            ("fr-CA", Language::Fr),
            ("fra", Language::Fr),
            ("es", Language::Es),
            ("es-419", Language::Es),
            ("spa", Language::Es),
            ("zh", Language::Zh),
            ("zh-CN", Language::Zh),
            ("zh-Hans", Language::Zh),
            ("zh-TW", Language::Zh),
            ("tl", Language::Tl),
            ("tl-PH", Language::Tl),
            ("fil", Language::Tl),
            ("fil-PH", Language::Tl),
            ("it", Language::UiOnly("it")),
            ("pt", Language::UiOnly("pt")),
            ("pt-BR", Language::UiOnly("pt-BR")),
            ("ru", Language::UiOnly("ru")),
            ("ja", Language::UiOnly("ja")),
            ("el", Language::De),
            ("", Language::De),
        ] {
            assert_eq!(Language::from_code(code), expected, "code: {code}");
        }
        for language in [
            Language::De,
            Language::En,
            Language::Fr,
            Language::Es,
            Language::Zh,
            Language::Tl,
        ] {
            assert_eq!(Language::from_code(language.code()), language);
        }
        for code in Language::UI_ONLY {
            assert!(
                matches!(Language::from_code(code), Language::UiOnly(_)),
                "code: {code}"
            );
        }
    }

    #[test]
    fn every_species_has_a_complete_english_translation() {
        assert_eq!(en::EN_CATALOG.len(), CATALOG.len());
        for care in CATALOG {
            let english = localized(care, Language::En);
            assert_eq!(english.key, care.key);
            assert_eq!(english.botanical_name, care.botanical_name);
            assert!(!english.display_name.is_empty(), "{}", care.key);
            assert!(!english.aliases.is_empty(), "{} needs EN aliases", care.key);
            assert!(!english.care_notes.is_empty(), "{}", care.key);
            assert!(!english.health_signs.is_empty(), "{}", care.key);
            // No German prose may leak into the English view.
            assert!(
                !english.care_notes.contains("Umtopfen"),
                "{} still has German care notes",
                care.key
            );
            assert!(
                english.care_notes.contains("Repotting"),
                "{} lost the repotting hint in translation",
                care.key
            );
            assert!(
                !english.health_signs.contains("Staunässe"),
                "{} still has German health signs",
                care.key
            );
        }

        // Localization must never change care values.
        let care = find("monstera").unwrap();
        let german = localized(care, Language::De);
        assert_eq!(german.display_name, "Monstera");
        assert_eq!(german.care_notes, care.care_notes);
        assert_eq!(german.aliases, care.aliases);
        assert_eq!(care.watering_interval_days, 7);
        assert_eq!(care.amount_ml, 400);
    }

    #[test]
    fn english_suggestions_accept_both_languages() {
        assert_eq!(suggest_in("", Language::En).len(), 201);
        assert!(suggest_in("snake plant", Language::En)
            .iter()
            .any(|care| care.key == "sansevieria"));
        // German search terms keep working for English users.
        assert!(suggest_in("Bogenhanf", Language::En)
            .iter()
            .any(|care| care.key == "sansevieria"));
        assert!(suggest_in("Basil", Language::En)
            .iter()
            .any(|care| care.key == "basilikum"));
        assert!(suggest_in("Venus", Language::En)
            .iter()
            .any(|care| care.key == "venus-flytrap"));
        // The default German API is unchanged.
        assert!(suggest("bogen")
            .iter()
            .any(|care| care.key == "sansevieria"));
    }

    #[test]
    fn every_species_has_a_growth_form() {
        for care in CATALOG {
            assert!(
                growth_form(care.key).is_some(),
                "{} has no growth form for tier-2 prose",
                care.key
            );
        }
    }

    #[test]
    fn all_six_languages_cover_every_species() {
        assert_eq!(tier2::NAMES.len(), CATALOG.len());
        assert_eq!(forms::RESEARCHED_FORMS.len(), 26);
        for language in [
            Language::De,
            Language::En,
            Language::Fr,
            Language::Es,
            Language::Zh,
            Language::Tl,
        ] {
            for care in CATALOG {
                let text = localized(care, language);
                assert_eq!(text.key, care.key);
                assert_eq!(text.botanical_name, care.botanical_name);
                assert!(!text.display_name.is_empty(), "{language:?} {}", care.key);
                assert!(!text.care_notes.is_empty(), "{language:?} {}", care.key);
                assert!(!text.health_signs.is_empty(), "{language:?} {}", care.key);
                if language != Language::De {
                    assert!(
                        !text.care_notes.contains("Umtopfen"),
                        "{language:?} {}: German notes leaked",
                        care.key
                    );
                    assert!(
                        !text.health_signs.contains("Staunässe"),
                        "{language:?} {}: German signs leaked",
                        care.key
                    );
                }
            }
            assert_eq!(suggest_in("", language).len(), 201);
        }
    }

    #[test]
    fn tier2_suggestions_accept_localized_and_foreign_names() {
        for language in [Language::Fr, Language::Es, Language::Zh, Language::Tl] {
            assert!(
                suggest_in("Bogenhanf", language)
                    .iter()
                    .any(|care| care.key == "sansevieria"),
                "German term must still work for {language:?}"
            );
            assert!(
                suggest_in("Snake", language)
                    .iter()
                    .any(|care| care.key == "sansevieria"),
                "English term must still work for {language:?}"
            );
            let (notes, _) = species_text("monstera", language).unwrap();
            assert_eq!(
                localized(find("monstera").unwrap(), language).care_notes,
                notes,
                "{language:?} must use species-specific prose"
            );
        }
        assert!(suggest_in("Kalamansi", Language::Tl)
            .iter()
            .any(|care| care.key == "calamondin"));
        assert!(suggest_in("捕蝇草", Language::Zh)
            .iter()
            .any(|care| care.key == "venus-flytrap"));
        assert!(suggest_in("Basilic", Language::Fr)
            .iter()
            .any(|care| care.key == "basilikum"));
        assert!(suggest_in("Albahaca", Language::Es)
            .iter()
            .any(|care| care.key == "basilikum"));
    }

    #[test]
    fn tier2_species_prose_covers_all_researched_entries() {
        const RESEARCHED: &[&str] = &[
            "monstera",
            "sansevieria",
            "ficus",
            "pothos",
            "spider-plant",
            "cactus",
            "peace-lily",
            "aloe",
            "calathea",
            "maranta",
            "fiddle-leaf-fig",
            "dragon-tree",
            "zz-plant",
            "pilea",
            "jade-plant",
            "crassula-swaziensis",
            "holiday-cactus",
            "orchid",
            "boston-fern",
            "weeping-fig",
            "hoya",
            "african-violet",
            "cast-iron-plant",
            "tradescantia",
            "syngonium",
            "parlor-palm",
            "monstera-adansonii",
            "philodendron-birkin",
            "alocasia-zebrina",
            "calathea-medallion",
            "phlebodium-aureum",
            "dypsis-lutescens",
            "howea-forsteriana",
            "hoya-kerrii",
            "peperomia-argyreia",
            "sansevieria-cylindrica",
            "rhipsalis-baccifera",
            "ficus-microcarpa",
            "philodendron-gloriosum",
            "philodendron-micans",
            "alocasia-black-velvet",
            "anthurium-clarinervium",
            "scindapsus-pictus",
            "rhaphidophora-tetrasperma",
            "epipremnum-pinnatum",
            "calathea-lancifolia",
            "calathea-zebrina",
            "stromanthe-triostar",
            "dracaena-fragrans",
            "aglaonema-silver-bay",
            "coleus",
            "hypoestes-phyllostachya",
            "ceropegia-woodii",
            "curio-rowleyanus",
            "tillandsia",
            "dendrobium-nobile",
            "gardenia-jasminoides",
            "camellia-japonica",
            "bougainvillea",
            "fuchsia",
            "clivia",
            "azalea",
            "opuntia-microdasys",
        ];
        const SPECIAL: &[&str] = &[
            "echeveria",
            "lithops",
            "sternwurz",
            "venus-flytrap",
            "calamondin",
            "basilikum",
            "minze",
            "speisezwiebel",
            "begonia",
            "weihnachtsstern",
            "bergaster",
            "dieffenbachie",
        ];
        assert_eq!(RESEARCHED.len() + SPECIAL.len(), 75);
        for language in [Language::Fr, Language::Es, Language::Zh, Language::Tl] {
            for key in RESEARCHED.iter().chain(SPECIAL.iter()) {
                let (notes, _) = species_text(key, language)
                    .unwrap_or_else(|| panic!("{language:?} {key}: no species text"));
                assert!(!notes.is_empty(), "{language:?} {key}");
                assert!(
                    !notes.contains("Umtopfen"),
                    "{language:?} {key}: German leaked"
                );
            }
            // The 25 researched + venus-flytrap also have own health signs.
            for key in RESEARCHED.iter().chain(std::iter::once(&"venus-flytrap")) {
                let (_, signs) = species_text(key, language).unwrap();
                assert!(!signs.is_empty(), "{language:?} {key}: missing signs");
            }
        }
    }

    #[test]
    fn ui_only_languages_use_the_english_catalogue() {
        for code in Language::UI_ONLY {
            let language = Language::from_code(code);
            assert!(matches!(language, Language::UiOnly(_)), "code: {code}");
            let care = find("sansevieria").unwrap();
            let english = localized(care, Language::En);
            let ui = localized(care, language);
            assert_eq!(ui.display_name, english.display_name, "code: {code}");
            assert_eq!(ui.care_notes, english.care_notes, "code: {code}");
            assert_eq!(ui.health_signs, english.health_signs, "code: {code}");
            assert_eq!(ui.key, care.key);
            assert_eq!(ui.botanical_name, care.botanical_name);
        }
        assert_eq!(suggest_in("", Language::UiOnly("it")).len(), 201);
    }

    #[test]
    fn light_and_winter_heating_shape_the_seasonal_profile() {
        let care = find("monstera").unwrap();
        let indoor = PlantClimate::new(PlantLocation::Indoor, LightLevel::Indirect, false);
        let heated = PlantClimate::new(PlantLocation::Indoor, LightLevel::Indirect, true);
        let base = |season| season_multiplier(care, season);

        // Heating shortens the winter interval and nothing else.
        assert!(season_multiplier_for(care, Season::Winter, heated) < base(Season::Winter));
        assert_eq!(
            season_multiplier_for(care, Season::Winter, indoor),
            base(Season::Winter)
        );
        assert_eq!(
            season_multiplier_for(care, Season::Summer, heated),
            base(Season::Summer)
        );
        assert_eq!(
            season_multiplier_for(care, Season::Spring, heated),
            base(Season::Spring)
        );

        // A seasonal plant is indoors in winter: no winter rest, no sun factor
        // — unless the room is heated in winter.
        let seasonal = PlantClimate::new(PlantLocation::OutdoorSeasonal, LightLevel::Direct, false);
        let yearly = PlantClimate::new(PlantLocation::OutdoorYearRound, LightLevel::Direct, false);
        assert!(
            (season_multiplier_for(care, Season::Winter, seasonal) - base(Season::Winter)).abs()
                < 1e-9
        );
        assert!(
            season_multiplier_for(care, Season::Winter, yearly)
                > season_multiplier_for(care, Season::Winter, seasonal)
        );
        let seasonal_heated =
            PlantClimate::new(PlantLocation::OutdoorSeasonal, LightLevel::Direct, true);
        assert!(
            season_multiplier_for(care, Season::Winter, seasonal_heated)
                < season_multiplier_for(care, Season::Winter, seasonal)
        );

        // Outdoors full sun dries faster than shade; indoors light does not
        // touch the interval.
        let sun = PlantClimate::new(PlantLocation::OutdoorSeasonal, LightLevel::Direct, false);
        let shade = PlantClimate::new(PlantLocation::OutdoorSeasonal, LightLevel::Low, false);
        assert!(
            season_multiplier_for(care, Season::Summer, sun)
                < season_multiplier_for(care, Season::Summer, shade)
        );
        let indoor_sun = PlantClimate::new(PlantLocation::Indoor, LightLevel::Direct, false);
        assert_eq!(
            season_multiplier_for(care, Season::Summer, indoor_sun),
            base(Season::Summer)
        );

        // A year-round outdoor plant is never "heated": the normalized profile
        // from a plant drops that flag.
        let mut plant = Plant::new("Balkon");
        plant.location = PlantLocation::OutdoorYearRound;
        plant.light = LightLevel::Bright;
        plant.heated_in_winter = true;
        let profile = PlantClimate::from_plant(&plant);
        assert!(!profile.heated_in_winter);
        assert_eq!(profile.light, LightLevel::Bright);
    }
}
