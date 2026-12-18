//! Watering recommendation based on species, pot size and substrate (#17).
//!
//! The calculation is a transparent orientation heuristic, not a precise
//! formula: the researched species `amount_ml` is the starting value for a
//! standard pot (~2 L, about 14 cm diameter x 13 cm height), scaled linearly
//! with the cylinder volume estimated from user-entered diameter/height and
//! clamped to 0.4..2.5x. Substrate, pot material and drainage adjust the
//! watering method and waterlogging risk hints. Sources and assumptions live
//! in `docs/PLANT_CARE_RESEARCH.md`; every value stays user-overridable.

use crate::catalog::Language;
use crate::model::{PotMaterial, Substrate};
use serde::Serialize;

/// Reference volume of the catalog `amount_ml` starting values (≈14 x 13 cm).
pub const REFERENCE_POT_VOLUME_ML: f64 = 2000.0;
/// Lower/upper scaling bounds for very small/large pots.
pub const MIN_POT_FACTOR: f64 = 0.4;
pub const MAX_POT_FACTOR: f64 = 2.5;

/// Species where watering from below protects sensitive foliage/rosettes
/// (documented in `docs/PLANT_CARE_RESEARCH.md`).
const BOTTOM_WATERING_KEYS: &[&str] = &[
    "african-violet",
    "calathea",
    "maranta",
    "begonia",
    "knollenbegonie",
    "alpenveilchen",
    "streptocarpus",
];

pub struct WateringInput<'a> {
    pub species_key: Option<&'a str>,
    pub base_amount_ml: u32,
    pub pot_diameter_cm: Option<u32>,
    pub pot_height_cm: Option<u32>,
    pub pot_material: Option<PotMaterial>,
    pub drainage: Option<bool>,
    pub substrate: Option<Substrate>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WateringAdvice {
    pub recommended_ml: u32,
    pub base_amount_ml: u32,
    pub pot_volume_ml: Option<u32>,
    pub uses_pot_size: bool,
    /// `thorough`, `bottom`, `flush`, `soak_dry` or `careful`.
    pub method: &'static str,
    pub method_text: String,
    /// `low`, `medium` or `high`.
    pub risk: &'static str,
    pub risk_label: String,
    pub risk_text: String,
    pub hints: Vec<String>,
    pub disclaimer: String,
}

#[derive(Clone, Copy)]
enum Method {
    Thorough,
    Bottom,
    Flush,
    SoakDry,
    Careful,
}

impl Method {
    fn key(self) -> &'static str {
        match self {
            Self::Thorough => "thorough",
            Self::Bottom => "bottom",
            Self::Flush => "flush",
            Self::SoakDry => "soak_dry",
            Self::Careful => "careful",
        }
    }
}

#[derive(Clone, Copy)]
enum Risk {
    Low,
    Medium,
    High,
}

impl Risk {
    fn key(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

#[derive(Clone, Copy)]
enum Hint {
    Splash,
    Terracotta,
    Plastic,
    Peat,
    Mineral,
    CactusSub,
    OrchidSub,
    UnknownDrainage,
    NoPotSize,
}

fn effective(language: Language) -> Language {
    match language {
        Language::UiOnly(_) => Language::En,
        other => other,
    }
}

fn method_text(language: Language, method: Method) -> &'static str {
    match effective(language) {
        Language::De => match method {
            Method::Thorough => "Durchdringend gießen, bis Wasser unten aus dem Abzugsloch austritt; Überschuss nach 10–20 Minuten aus dem Untersetzer leeren.",
            Method::Bottom => "Von unten gießen: Topf ca. 20–30 Minuten in ein Wasserbad stellen, bis die Oberfläche feucht ist, dann gut abtropfen lassen; kein Wasser im Übertopf stehen lassen.",
            Method::Flush => "Gründlich durchspülen oder kurz tauchen, gut abtropfen lassen; Orchideenrinde nie dauerhaft nass halten.",
            Method::SoakDry => "Durchdringend gießen und danach das Substrat vollständig abtrocknen lassen; Staunässe vermeiden.",
            Method::Careful => "Keine Drainage: nur vorsichtig und portionsweise gießen, Wasser sofort aus dem Übertopf entfernen; langfristig einen Topf mit Abzugsloch verwenden.",
        },
        Language::En => match method {
            Method::Thorough => "Water thoroughly until water runs out of the drainage hole; empty excess water from the saucer after 10-20 minutes.",
            Method::Bottom => "Water from below: stand the pot in a water bath for about 20-30 minutes until the surface is moist, then drain well; never leave water standing in the outer pot.",
            Method::Flush => "Flush thoroughly or soak briefly, then drain well; never keep orchid bark permanently wet.",
            Method::SoakDry => "Water thoroughly and then let the substrate dry out completely; avoid waterlogging.",
            Method::Careful => "No drainage: water carefully in small portions and remove water from the outer pot immediately; use a pot with a drainage hole in the long term.",
        },
        Language::Fr => match method {
            Method::Thorough => "Arroser abondamment jusqu'à ce que l'eau sorte du trou de drainage ; vider l'excédent de la soucoupe après 10-20 minutes.",
            Method::Bottom => "Arroser par le dessous : laisser le pot environ 20-30 minutes dans un bain d'eau jusqu'à ce que la surface soit humide, puis bien égoutter ; ne jamais laisser d'eau dans le cache-pot.",
            Method::Flush => "Rincer abondamment ou faire tremper brièvement, puis bien égoutter ; ne jamais laisser l'écorce d'orchidée détrempée.",
            Method::SoakDry => "Arroser abondamment puis laisser sécher complètement le substrat ; éviter l'eau stagnante.",
            Method::Careful => "Pas de drainage : arroser prudemment par petites quantités et retirer immédiatement l'eau du cache-pot ; utiliser à terme un pot avec trou de drainage.",
        },
        Language::Es => match method {
            Method::Thorough => "Regar a fondo hasta que salga agua por el orificio de drenaje; vaciar el exceso del plato después de 10-20 minutos.",
            Method::Bottom => "Regar por abajo: poner la maceta en un baño de agua unos 20-30 minutos hasta que la superficie esté húmeda y luego escurrir bien; nunca dejar agua en el macetero exterior.",
            Method::Flush => "Enjuagar a fondo o remojar brevemente y escurrir bien; nunca mantener la corteza de orquídea permanentemente mojada.",
            Method::SoakDry => "Regar a fondo y después dejar secar por completo el sustrato; evitar el encharcamiento.",
            Method::Careful => "Sin drenaje: regar con cuidado en pequeñas porciones y retirar el agua del macetero de inmediato; a largo plazo usar una maceta con orificio de drenaje.",
        },
        Language::Zh => match method {
            Method::Thorough => "浇透，直到水从盆底排水孔流出；10–20分钟后倒掉托盘里的积水。",
            Method::Bottom => "底部吸水：把花盆放入水盆中约20–30分钟，直到表土湿润，然后充分沥干；不要让外盆积水。",
            Method::Flush => "彻底冲淋或短暂浸泡，然后充分沥干；兰花树皮不要长期潮湿。",
            Method::SoakDry => "浇透后让基质完全干透；避免积水。",
            Method::Careful => "无排水孔：小份谨慎浇水，并立即倒掉外盆积水；长期应换用带排水孔的花盆。",
        },
        Language::Tl => match method {
            Method::Thorough => "Diligin nang lubos hanggang tumulo ang tubig sa butas sa ilalim; ibuhos ang sobrang tubig sa plato pagkatapos ng 10-20 minuto.",
            Method::Bottom => "Diligin mula sa ilalim: ilagay ang paso sa palanggana ng tubig nang mga 20-30 minuto hanggang basa ang ibabaw, pagkatapos patuluin nang maayos; huwag hayaang may tubig sa panlabas na paso.",
            Method::Flush => "Banlawan nang lubos o ibabad nang maikli, pagkatapos patuluin; huwag panatilihing basang-basa ang orchid bark.",
            Method::SoakDry => "Diligin nang lubos at pagkatapos hayaang tuluyang matuyo ang substrate; iwasan ang tubig na nakatiim.",
            Method::Careful => "Walang drainage: magdilig nang maingat sa maliliit na bahagi at agad alisin ang tubig sa panlabas na paso; sa pangmatagalan gumamit ng paso na may butas.",
        },
        Language::UiOnly(_) => unreachable!("normalized to English"),
    }
}

fn risk_label(language: Language, risk: Risk) -> &'static str {
    match effective(language) {
        Language::De => match risk {
            Risk::Low => "gering",
            Risk::Medium => "mittel",
            Risk::High => "hoch",
        },
        Language::En => match risk {
            Risk::Low => "low",
            Risk::Medium => "medium",
            Risk::High => "high",
        },
        Language::Fr => match risk {
            Risk::Low => "faible",
            Risk::Medium => "moyen",
            Risk::High => "élevé",
        },
        Language::Es => match risk {
            Risk::Low => "bajo",
            Risk::Medium => "medio",
            Risk::High => "alto",
        },
        Language::Zh => match risk {
            Risk::Low => "低",
            Risk::Medium => "中",
            Risk::High => "高",
        },
        Language::Tl => match risk {
            Risk::Low => "mababa",
            Risk::Medium => "katamtaman",
            Risk::High => "mataas",
        },
        Language::UiOnly(_) => unreachable!("normalized to English"),
    }
}

fn risk_text(language: Language, risk: Risk) -> &'static str {
    match effective(language) {
        Language::De => match risk {
            Risk::Low => "Bei guter Drainage und passendem Substrat ist das Staunässe-Risiko gering – trotzdem Überschuss abgießen.",
            Risk::Medium => "Feuchtigkeit gut kontrollieren: vor dem Gießen die Erde prüfen und stehendes Wasser entfernen.",
            Risk::High => "Staunässe kann die Wurzeln schädigen. Topf mit Abzugsloch verwenden, Überschuss abgießen und die Erde vor dem nächsten Gießen antrocknen lassen.",
        },
        Language::En => match risk {
            Risk::Low => "With good drainage and a suitable substrate, waterlogging risk is low - still pour off excess water.",
            Risk::Medium => "Check moisture carefully before watering and remove standing water.",
            Risk::High => "Waterlogging can damage roots. Use a pot with a drainage hole, pour off excess water and let the soil dry somewhat before watering again.",
        },
        Language::Fr => match risk {
            Risk::Low => "Avec un bon drainage et un substrat adapté, le risque d'eau stagnante est faible - vider quand même l'excédent.",
            Risk::Medium => "Surveiller l'humidité : vérifier la terre avant d'arroser et retirer l'eau stagnante.",
            Risk::High => "L'eau stagnante peut abîmer les racines. Utiliser un pot avec trou de drainage, vider l'excédent et laisser la terre s'assécher un peu avant le prochain arrosage.",
        },
        Language::Es => match risk {
            Risk::Low => "Con buen drenaje y sustrato adecuado el riesgo de encharcamiento es bajo; aun así, vaciar el exceso.",
            Risk::Medium => "Controlar bien la humedad: comprobar la tierra antes de regar y retirar el agua estancada.",
            Risk::High => "El encharcamiento puede dañar las raíces. Usar maceta con orificio de drenaje, vaciar el exceso y dejar secar la tierra un poco antes del siguiente riego.",
        },
        Language::Zh => match risk {
            Risk::Low => "排水良好且基质合适时积水风险低——仍要倒掉多余积水。",
            Risk::Medium => "注意控制湿度：浇水前检查土壤，并清除积水。",
            Risk::High => "积水会损伤根系。请使用带排水孔的花盆，倒掉多余积水，并在下次浇水前让土壤稍微干燥。",
        },
        Language::Tl => match risk {
            Risk::Low => "Sa magandang drainage at angkop na substrate, mababa ang panganib ng tubig na nakatiim – ibuhos pa rin ang sobra.",
            Risk::Medium => "Suriin nang mabuti ang halumigmig bago magdilig at alisin ang nakatigil na tubig.",
            Risk::High => "Maaaring masira ng tubig na nakatiim ang mga ugat. Gumamit ng paso na may butas, ibuhos ang sobra at hayaang matuyo nang kaunti ang lupa bago muling diligin.",
        },
        Language::UiOnly(_) => unreachable!("normalized to English"),
    }
}

fn hint_text(language: Language, hint: Hint) -> &'static str {
    match effective(language) {
        Language::De => match hint {
            Hint::Splash => "Wasser langsam und nah an der Erde eingießen, um Spritzer und Blattflecken zu vermeiden.",
            Hint::Terracotta => "Ton ist porös und trocknet schneller aus – häufiger kontrollieren.",
            Hint::Plastic => "Kunststoff speichert Feuchtigkeit länger – Staunässe und Wasser im Übertopf prüfen.",
            Hint::Peat => "Torfhaltige Erde hält viel Wasser und wird beim Austrocknen leicht wasserabweisend – langsam mehrmals gießen.",
            Hint::Mineral => "Mineralische Mischungen drainieren schnell – häufiger kontrollieren, aber jedes Mal durchdringend gießen.",
            Hint::CactusSub => "Kakteensubstrat nur gießen, wenn es völlig trocken ist; danach komplett abtrocknen lassen.",
            Hint::OrchidSub => "Orchideenrinde hält wenig Wasser – gründlich durchspülen und gut abtropfen lassen.",
            Hint::UnknownDrainage => "Drainage nicht angegeben – der Topf sollte ein Abzugsloch haben; Überschuss nach dem Gießen abgießen.",
            Hint::NoPotSize => "Topfdurchmesser und -höhe angeben, um die Gießmenge an die Topfgröße anzupassen.",
        },
        Language::En => match hint {
            Hint::Splash => "Pour water slowly and close to the soil to avoid splashes and leaf spots.",
            Hint::Terracotta => "Terracotta is porous and dries faster - check more often.",
            Hint::Plastic => "Plastic retains moisture longer - check for waterlogging and water in the outer pot.",
            Hint::Peat => "Peat-based soil holds a lot of water and becomes water-repellent when dry - water slowly several times.",
            Hint::Mineral => "Mineral mixes drain quickly - check more often, but water thoroughly every time.",
            Hint::CactusSub => "Water cactus substrate only when completely dry; let it dry out fully afterwards.",
            Hint::OrchidSub => "Orchid bark holds little water - flush thoroughly and drain well.",
            Hint::UnknownDrainage => "Drainage not specified - the pot should have a drainage hole; pour off excess water after watering.",
            Hint::NoPotSize => "Enter pot diameter and height to adjust the amount to the pot size.",
        },
        Language::Fr => match hint {
            Hint::Splash => "Verser l'eau lentement et près de la terre pour éviter les éclaboussures et les taches sur les feuilles.",
            Hint::Terracotta => "La terre cuite est poreuse et sèche plus vite - contrôler plus souvent.",
            Hint::Plastic => "Le plastique retient plus longtemps l'humidité - vérifier l'eau stagnante et l'eau dans le cache-pot.",
            Hint::Peat => "La terre tourbeuse retient beaucoup d'eau et devient hydrophobe en séchant - arroser lentement plusieurs fois.",
            Hint::Mineral => "Les mélanges minéraux drainent vite - contrôler plus souvent, mais arroser abondamment à chaque fois.",
            Hint::CactusSub => "N'arroser le substrat cactus que lorsqu'il est complètement sec ; le laisser ensuite sécher entièrement.",
            Hint::OrchidSub => "L'écorce d'orchidée retient peu l'eau - rincer abondamment et bien égoutter.",
            Hint::UnknownDrainage => "Drainage non indiqué - le pot devrait avoir un trou de drainage ; vider l'excédent après l'arrosage.",
            Hint::NoPotSize => "Indiquer le diamètre et la hauteur du pot pour adapter la quantité à sa taille.",
        },
        Language::Es => match hint {
            Hint::Splash => "Verter el agua despacio y cerca de la tierra para evitar salpicaduras y manchas en las hojas.",
            Hint::Terracotta => "La terracota es porosa y se seca más rápido: comprobar con más frecuencia.",
            Hint::Plastic => "El plástico retiene la humedad más tiempo: revisar encharcamiento y agua en el macetero exterior.",
            Hint::Peat => "La tierra con turba retiene mucha agua y se vuelve repelente al secarse: regar despacio varias veces.",
            Hint::Mineral => "Las mezclas minerales drenan rápido: comprobar más a menudo, pero regar a fondo cada vez.",
            Hint::CactusSub => "Regar el sustrato de cactus solo cuando esté completamente seco; después dejar secar del todo.",
            Hint::OrchidSub => "La corteza de orquídea retiene poca agua: enjuagar a fondo y escurrir bien.",
            Hint::UnknownDrainage => "Drenaje no indicado: la maceta debería tener orificio de drenaje; vaciar el exceso tras regar.",
            Hint::NoPotSize => "Indica el diámetro y la altura de la maceta para ajustar la cantidad a su tamaño.",
        },
        Language::Zh => match hint {
            Hint::Splash => "慢慢浇水并靠近土壤，避免水花和叶斑。",
            Hint::Terracotta => "陶盆透气，干得更快——请更频繁检查。",
            Hint::Plastic => "塑料盆保水更久——注意积水和外盆中的水。",
            Hint::Peat => "泥炭土保水多，干后会疏水——请慢慢分多次浇水。",
            Hint::Mineral => "矿物混合基质排水快——更频繁检查，但每次都要浇透。",
            Hint::CactusSub => "仙人掌基质完全干透后再浇水；浇后让其完全干燥。",
            Hint::OrchidSub => "兰花树皮保水少——彻底冲淋并充分沥干。",
            Hint::UnknownDrainage => "未填写排水情况——花盆应有排水孔；浇水后倒掉多余积水。",
            Hint::NoPotSize => "填写花盆直径和高度，以便按盆大小调整水量。",
        },
        Language::Tl => match hint {
            Hint::Splash => "Dahan-dahang magbuhos ng tubig malapit sa lupa upang maiwasan ang tilamsik at batik sa dahon.",
            Hint::Terracotta => "Ang terracotta ay porous at mas mabilis matuyo – suriin nang mas madalas.",
            Hint::Plastic => "Mas matagal maghawak ng halumigmig ang plastik – suriin ang tubig na nakatiim at tubig sa panlabas na paso.",
            Hint::Peat => "Maraming tubig ang hinahawakan ng peat-based na lupa at nagiging water-repellent kapag tuyo – dahan-dahang magdilig nang paulit-ulit.",
            Hint::Mineral => "Mabilis mag-drain ang mineral mixes – suriin nang mas madalas, ngunit diligin nang lubos bawat beses.",
            Hint::CactusSub => "Diligin lamang ang cactus substrate kapag tuluyang tuyo; pagkatapos hayaang matuyo nang lubos.",
            Hint::OrchidSub => "Kaunti ang tubig na hinahawakan ng orchid bark – banlawan nang lubos at patuluin nang maayos.",
            Hint::UnknownDrainage => "Hindi nakasaad ang drainage – dapat may butas ang paso; ibuhos ang sobrang tubig pagkatapos magdilig.",
            Hint::NoPotSize => "Ilagay ang diyametro at taas ng paso upang maitugma ang dami sa laki ng paso.",
        },
        Language::UiOnly(_) => unreachable!("normalized to English"),
    }
}

fn disclaimer(language: Language) -> &'static str {
    match effective(language) {
        Language::De => "Orientierung, keine exakte Messung – Topf, Substrat und Wuchs beeinflussen den Wasserbedarf. Vor dem Gießen die Erde prüfen.",
        Language::En => "Orientation, not an exact measurement - pot, substrate and growth affect water demand. Check the soil before watering.",
        Language::Fr => "Orientation, pas une mesure exacte - pot, substrat et croissance influencent le besoin en eau. Vérifier la terre avant d'arroser.",
        Language::Es => "Orientación, no una medición exacta: maceta, sustrato y crecimiento influyen en la necesidad de agua. Comprobar la tierra antes de regar.",
        Language::Zh => "仅为参考，不是精确测量——花盆、基质和生长状态都会影响需水量。浇水前请检查土壤。",
        Language::Tl => "Gabay lamang, hindi eksaktong sukat – nakakaapekto sa pangangailangan ng tubig ang paso, substrate at paglaki. Suriin ang lupa bago magdilig.",
        Language::UiOnly(_) => unreachable!("normalized to English"),
    }
}

pub fn advice(input: &WateringInput, language: Language) -> WateringAdvice {
    let base = input.base_amount_ml.max(50);
    let pot_volume = match (input.pot_diameter_cm, input.pot_height_cm) {
        (Some(diameter), Some(height)) if diameter >= 3 && height >= 3 => {
            let radius = diameter.min(100) as f64 / 2.0;
            let height = height.min(100) as f64;
            Some(std::f64::consts::PI * radius * radius * height)
        }
        _ => None,
    };
    let (recommended_ml, uses_pot_size) = match pot_volume {
        Some(volume) => {
            let factor = (volume / REFERENCE_POT_VOLUME_ML).clamp(MIN_POT_FACTOR, MAX_POT_FACTOR);
            let raw = base as f64 * factor;
            let rounded = ((raw / 25.0).round() * 25.0).max(50.0) as u32;
            (rounded, true)
        }
        None => (base, false),
    };

    let no_drainage = input.drainage == Some(false);
    let risk = if no_drainage {
        Risk::High
    } else if input.drainage.is_none()
        || (input.substrate == Some(Substrate::PeatBased)
            && input.pot_material == Some(PotMaterial::Plastic)
            && input.drainage == Some(true))
    {
        Risk::Medium
    } else {
        Risk::Low
    };

    let bottom_watering = input
        .species_key
        .is_some_and(|key| BOTTOM_WATERING_KEYS.contains(&key));
    let method = if no_drainage {
        Method::Careful
    } else if input.substrate == Some(Substrate::OrchidBark) {
        Method::Flush
    } else if bottom_watering {
        Method::Bottom
    } else if input.substrate == Some(Substrate::Cactus) {
        Method::SoakDry
    } else {
        Method::Thorough
    };

    let mut hint_keys = vec![Hint::Splash];
    match input.pot_material {
        Some(PotMaterial::Terracotta) => hint_keys.push(Hint::Terracotta),
        Some(PotMaterial::Plastic) => hint_keys.push(Hint::Plastic),
        None => {}
    }
    match input.substrate {
        Some(Substrate::PeatBased) => hint_keys.push(Hint::Peat),
        Some(Substrate::Mineral) => hint_keys.push(Hint::Mineral),
        Some(Substrate::Cactus) => hint_keys.push(Hint::CactusSub),
        Some(Substrate::OrchidBark) => hint_keys.push(Hint::OrchidSub),
        None => {}
    }
    if input.drainage.is_none() {
        hint_keys.push(Hint::UnknownDrainage);
    }
    if !uses_pot_size {
        hint_keys.push(Hint::NoPotSize);
    }

    WateringAdvice {
        recommended_ml,
        base_amount_ml: base,
        pot_volume_ml: pot_volume.map(|volume| volume.round() as u32),
        uses_pot_size,
        method: method.key(),
        method_text: method_text(language, method).to_string(),
        risk: risk.key(),
        risk_label: risk_label(language, risk).to_string(),
        risk_text: risk_text(language, risk).to_string(),
        hints: hint_keys
            .into_iter()
            .map(|hint| hint_text(language, hint).to_string())
            .collect(),
        disclaimer: disclaimer(language).to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pot_volume_scales_species_amount_and_rounds_to_25() {
        let small = advice(
            &WateringInput {
                species_key: Some("monstera"),
                base_amount_ml: 400,
                pot_diameter_cm: Some(10),
                pot_height_cm: Some(8),
                pot_material: Some(PotMaterial::Terracotta),
                drainage: Some(true),
                substrate: Some(Substrate::PeatBased),
            },
            Language::De,
        );
        // Volume ~628 ml -> factor clamped to 0.4 -> 160 ml, rounded to 150 ml.
        assert_eq!(small.recommended_ml, 150);
        assert!(small.uses_pot_size);
        assert_eq!(small.risk, "low");

        let standard = advice(
            &WateringInput {
                species_key: Some("monstera"),
                base_amount_ml: 400,
                pot_diameter_cm: Some(14),
                pot_height_cm: Some(13),
                pot_material: Some(PotMaterial::Plastic),
                drainage: Some(true),
                substrate: None,
            },
            Language::De,
        );
        // Volume ~2001 ml -> factor ~1.0 -> 400 ml.
        assert_eq!(standard.recommended_ml, 400);
        assert_eq!(standard.pot_volume_ml, Some(2001));
        assert!(standard
            .hints
            .iter()
            .any(|hint| hint.contains("Kunststoff")));
    }

    #[test]
    fn missing_pot_data_falls_back_to_species_amount() {
        let advice = advice(
            &WateringInput {
                species_key: Some("ficus"),
                base_amount_ml: 350,
                pot_diameter_cm: None,
                pot_height_cm: None,
                pot_material: None,
                drainage: None,
                substrate: None,
            },
            Language::En,
        );
        assert_eq!(advice.recommended_ml, 350);
        assert!(!advice.uses_pot_size);
        assert_eq!(advice.risk, "medium");
        assert_eq!(advice.method, "thorough");
        assert!(advice.hints.iter().any(|hint| hint.contains("drainage")));
    }

    #[test]
    fn no_drainage_raises_risk_and_changes_method() {
        let advice = advice(
            &WateringInput {
                species_key: Some("monstera"),
                base_amount_ml: 400,
                pot_diameter_cm: Some(16),
                pot_height_cm: Some(14),
                pot_material: Some(PotMaterial::Plastic),
                drainage: Some(false),
                substrate: Some(Substrate::PeatBased),
            },
            Language::De,
        );
        assert_eq!(advice.risk, "high");
        assert_eq!(advice.method, "careful");
        assert!(advice.method_text.contains("Drainage"));
        assert!(advice.hints.iter().any(|hint| hint.contains("Torf")));
    }

    #[test]
    fn substrate_and_species_select_bottom_or_orchid_methods() {
        let bottom = advice(
            &WateringInput {
                species_key: Some("african-violet"),
                base_amount_ml: 80,
                pot_diameter_cm: Some(10),
                pot_height_cm: Some(9),
                pot_material: Some(PotMaterial::Plastic),
                drainage: Some(true),
                substrate: Some(Substrate::PeatBased),
            },
            Language::De,
        );
        assert_eq!(bottom.method, "bottom");
        assert!(bottom.method_text.contains("Von unten"));

        let orchid = advice(
            &WateringInput {
                species_key: Some("orchid"),
                base_amount_ml: 200,
                pot_diameter_cm: Some(12),
                pot_height_cm: Some(12),
                pot_material: Some(PotMaterial::Plastic),
                drainage: Some(true),
                substrate: Some(Substrate::OrchidBark),
            },
            Language::En,
        );
        assert_eq!(orchid.method, "flush");
        assert_eq!(orchid.risk, "low");
    }

    #[test]
    fn advice_is_localized_in_all_full_languages() {
        for language in [
            Language::De,
            Language::En,
            Language::Fr,
            Language::Es,
            Language::Zh,
            Language::Tl,
            Language::UiOnly("it"),
        ] {
            let advice = advice(
                &WateringInput {
                    species_key: Some("monstera"),
                    base_amount_ml: 400,
                    pot_diameter_cm: Some(14),
                    pot_height_cm: Some(13),
                    pot_material: Some(PotMaterial::Terracotta),
                    drainage: Some(true),
                    substrate: Some(Substrate::Mineral),
                },
                language,
            );
            assert!(!advice.method_text.trim().is_empty());
            assert!(!advice.risk_label.trim().is_empty());
            assert!(!advice.risk_text.trim().is_empty());
            assert!(!advice.disclaimer.trim().is_empty());
            assert!(advice.hints.iter().all(|hint| !hint.trim().is_empty()));
        }
    }
}
