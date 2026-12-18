//! Frost-/Winterhärte je Art und typische Winterhärtezone je Land.
//!
//! Grundlage sind die öffentlich dokumentierten Winterhärte-Einstufungen der
//! Royal Horticultural Society (RHS „H“-Skala) und der USDA-Plant-Hardiness-
//! Zonen. Beide Skalen sind **Bänder**, keine Messwerte: eine Einstufung sagt,
//! welchen tiefsten Winterwert eine Art im Freien üblicherweise übersteht,
//! nicht die exakte Grenze. Deshalb rechnet die App mit der **unteren Grenze**
//! des jeweiligen Bands und formuliert Warnungen als Hinweis, nie als Verbot.
//!
//! Die Zuordnung je Art steht in [`HARDINESS`] (eine Zeile pro Katalog-Art,
//! Test `every_species_has_a_hardiness_entry`), die Länderzonen in
//! [`COUNTRY_ZONES`]. Quellen und Ableitungsregeln:
//! `docs/PLANT_CARE_RESEARCH.md`.

use serde::{Deserialize, Serialize};

/// Jugendphase: junge Pflanzen sind je nach Art deutlich empfindlicher
/// (RHS/Extension-Richtwerte nennen 2–4 °C). Wir rechnen mit einem
/// konservativen Aufschlag auf die Frostgrenze, nicht mit einem zweiten
/// Datensatz pro Art.
pub const JUVENILE_OFFSET_C: i32 = 4;

/// Bis zu diesem Alter gilt eine Pflanze als Jungpflanze.
pub const JUVENILE_YEARS: f64 = 2.0;

/// Frosthärte in Stufen (RHS/USDA-Bänder).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hardiness {
    /// Nicht frosthart (USDA 10–13): Schaden schon bei leichtem Frost.
    Tender,
    /// Leicht frosthart (USDA 9): kurze Fröste bis etwa −5 °C.
    HalfHardy,
    /// Frosthart (USDA 8): bis etwa −10 °C.
    FrostHardy,
    /// Winterhart (USDA 7): bis etwa −15 °C.
    Hardy,
    /// Sehr winterhart (USDA ≤ 5): hält −30 °C und kälter aus.
    VeryHardy,
}

impl Hardiness {
    /// Untere Grenze des Bands in °C.
    pub fn min_temp_c(self) -> i32 {
        match self {
            Hardiness::Tender => 2,
            Hardiness::HalfHardy => -5,
            Hardiness::FrostHardy => -10,
            Hardiness::Hardy => -15,
            Hardiness::VeryHardy => -30,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Hardiness::Tender => "tender",
            Hardiness::HalfHardy => "half_hardy",
            Hardiness::FrostHardy => "frost_hardy",
            Hardiness::Hardy => "hardy",
            Hardiness::VeryHardy => "very_hardy",
        }
    }
}

/// Eine Zeile pro Katalog-Art. Die Reihenfolge folgt `CATALOG`.
pub static HARDINESS: &[(&str, Hardiness)] = &[
    // --- Tropische Zimmerpflanzen (USDA 10+, kein Frost) ------------------
    ("monstera", Hardiness::Tender),
    ("sansevieria", Hardiness::HalfHardy),
    ("ficus", Hardiness::Tender),
    ("pothos", Hardiness::Tender),
    ("spider-plant", Hardiness::HalfHardy),
    ("cactus", Hardiness::HalfHardy),
    ("peace-lily", Hardiness::Tender),
    ("aloe", Hardiness::FrostHardy),
    ("calathea", Hardiness::Tender),
    ("maranta", Hardiness::Tender),
    ("fiddle-leaf-fig", Hardiness::Tender),
    ("dragon-tree", Hardiness::Tender),
    ("zz-plant", Hardiness::HalfHardy),
    ("pilea", Hardiness::HalfHardy),
    ("jade-plant", Hardiness::HalfHardy),
    ("crassula-swaziensis", Hardiness::HalfHardy),
    ("holiday-cactus", Hardiness::HalfHardy),
    ("orchid", Hardiness::Tender),
    ("boston-fern", Hardiness::HalfHardy),
    ("weeping-fig", Hardiness::Tender),
    ("hoya", Hardiness::Tender),
    ("african-violet", Hardiness::Tender),
    ("cast-iron-plant", Hardiness::FrostHardy),
    ("tradescantia", Hardiness::HalfHardy),
    ("syngonium", Hardiness::Tender),
    ("parlor-palm", Hardiness::Tender),
    // --- Sukkulenten ------------------------------------------------------
    ("echeveria", Hardiness::HalfHardy),
    ("haworthia", Hardiness::HalfHardy),
    ("lithops", Hardiness::HalfHardy),
    ("kalanchoe", Hardiness::HalfHardy),
    ("sedum", Hardiness::HalfHardy),
    ("sempervivum", Hardiness::VeryHardy),
    ("gasteria", Hardiness::HalfHardy),
    ("portulacaria", Hardiness::HalfHardy),
    ("sternwurz", Hardiness::Hardy),
    ("graptopetalum", Hardiness::HalfHardy),
    // --- Karnivoren -------------------------------------------------------
    ("venus-flytrap", Hardiness::VeryHardy),
    ("nepenthes", Hardiness::Tender),
    ("drosera", Hardiness::HalfHardy),
    ("sarracenia", Hardiness::VeryHardy),
    ("pinguicula", Hardiness::VeryHardy),
    // --- Zitrus (nur in milden Lagen winterhart) --------------------------
    ("calamondin", Hardiness::HalfHardy),
    ("zitrone", Hardiness::HalfHardy),
    ("limette", Hardiness::HalfHardy),
    ("orange", Hardiness::HalfHardy),
    ("mandarine", Hardiness::HalfHardy),
    ("kumquat", Hardiness::HalfHardy),
    ("grapefruit", Hardiness::HalfHardy),
    ("pomeranze", Hardiness::HalfHardy),
    // --- Kräuter ----------------------------------------------------------
    ("basilikum", Hardiness::Tender),
    ("minze", Hardiness::VeryHardy),
    ("petersilie", Hardiness::VeryHardy),
    ("schnittlauch", Hardiness::VeryHardy),
    ("dill", Hardiness::Hardy),
    ("koriander", Hardiness::HalfHardy),
    ("thymian", Hardiness::Hardy),
    ("rosmarin", Hardiness::FrostHardy),
    ("salbei", Hardiness::Hardy),
    ("oregano", Hardiness::VeryHardy),
    ("zitronenmelisse", Hardiness::VeryHardy),
    ("majoran", Hardiness::HalfHardy),
    // --- Zwiebeln / Gemüse ------------------------------------------------
    ("speisezwiebel", Hardiness::Hardy),
    ("knoblauch", Hardiness::VeryHardy),
    ("lauch", Hardiness::Hardy),
    ("schalotte", Hardiness::Hardy),
    ("fruehlingszwiebel", Hardiness::VeryHardy),
    ("tomate", Hardiness::Tender),
    ("paprika", Hardiness::Tender),
    ("gurke", Hardiness::Tender),
    ("zucchini", Hardiness::Tender),
    ("karotte", Hardiness::Hardy),
    ("radieschen", Hardiness::HalfHardy),
    ("salat", Hardiness::HalfHardy),
    // --- Blütenpflanzen ---------------------------------------------------
    ("begonia", Hardiness::Tender),
    ("knollenbegonie", Hardiness::Tender),
    ("alpenveilchen", Hardiness::Tender),
    ("streptocarpus", Hardiness::Tender),
    ("primel", Hardiness::VeryHardy),
    ("weihnachtsstern", Hardiness::Tender),
    ("amaryllis", Hardiness::HalfHardy),
    ("bergaster", Hardiness::VeryHardy),
    // --- Farne ------------------------------------------------------------
    ("frauenhaarfarn", Hardiness::HalfHardy),
    ("saumfarn", Hardiness::Tender),
    ("geweihfarn", Hardiness::Tender),
    ("nestfarn", Hardiness::Tender),
    ("davallia", Hardiness::Tender),
    // --- Blattschmuck -----------------------------------------------------
    ("philodendron", Hardiness::Tender),
    ("dieffenbachie", Hardiness::Tender),
    ("alocasia", Hardiness::Tender),
    ("aglaonema", Hardiness::Tender),
    ("anthurium", Hardiness::Tender),
    ("caladium", Hardiness::Tender),
    ("fittonia", Hardiness::Tender),
    ("peperomia", Hardiness::Tender),
    // --- Große Zimmerpflanzen / Kübel -------------------------------------
    ("strelitzia", Hardiness::HalfHardy),
    ("kroton", Hardiness::Tender),
    ("yucca", Hardiness::HalfHardy),
    ("cordyline", Hardiness::HalfHardy),
    ("schefflera", Hardiness::Tender),
    ("zimmertanne", Hardiness::Tender),
    ("hibiskus", Hardiness::HalfHardy),
    // --- 102-201: 100 weitere Arten ---
    ("monstera-adansonii", Hardiness::Tender),
    ("philodendron-birkin", Hardiness::Tender),
    ("philodendron-gloriosum", Hardiness::Tender),
    ("philodendron-micans", Hardiness::Tender),
    ("alocasia-zebrina", Hardiness::Tender),
    ("alocasia-black-velvet", Hardiness::Tender),
    ("anthurium-clarinervium", Hardiness::Tender),
    ("anthurium-crystallinum", Hardiness::Tender),
    ("epipremnum-pinnatum", Hardiness::Tender),
    ("scindapsus-pictus", Hardiness::Tender),
    ("rhaphidophora-tetrasperma", Hardiness::Tender),
    ("zantedeschia-aethiopica", Hardiness::HalfHardy),
    ("colocasia-esculenta", Hardiness::HalfHardy),
    ("calathea-medallion", Hardiness::Tender),
    ("calathea-lancifolia", Hardiness::Tender),
    ("calathea-zebrina", Hardiness::Tender),
    ("ctenanthe-burle-marxii", Hardiness::Tender),
    ("stromanthe-triostar", Hardiness::Tender),
    ("dracaena-reflexa", Hardiness::Tender),
    ("dracaena-fragrans", Hardiness::Tender),
    ("dracaena-sanderiana", Hardiness::Tender),
    ("aglaonema-silver-bay", Hardiness::Tender),
    ("dieffenbachia-amoena", Hardiness::Tender),
    ("homalomena-rubescens", Hardiness::Tender),
    ("coleus", Hardiness::Tender),
    ("hypoestes-phyllostachya", Hardiness::Tender),
    ("pilea-cadierei", Hardiness::Tender),
    ("hoya-kerrii", Hardiness::Tender),
    ("peperomia-argyreia", Hardiness::Tender),
    ("phlebodium-aureum", Hardiness::HalfHardy),
    ("pellaea-rotundifolia", Hardiness::HalfHardy),
    ("polypodium-vulgare", Hardiness::VeryHardy),
    ("asplenium-bulbiferum", Hardiness::Tender),
    ("cyrtomium-falcatum", Hardiness::HalfHardy),
    ("blechnum-gibbum", Hardiness::Tender),
    ("microsorum-diversifolium", Hardiness::Tender),
    ("didymochlaena-truncatula", Hardiness::Tender),
    ("chamaerops-humilis", Hardiness::Hardy),
    ("trachycarpus-fortunei", Hardiness::Hardy),
    ("washingtonia-filifera", Hardiness::HalfHardy),
    ("phoenix-canariensis", Hardiness::HalfHardy),
    ("livistona-chinensis", Hardiness::HalfHardy),
    ("rhapis-excelsa", Hardiness::Tender),
    ("butia-capitata", Hardiness::Hardy),
    ("syagrus-romanzoffiana", Hardiness::Tender),
    ("dypsis-lutescens", Hardiness::Tender),
    ("howea-forsteriana", Hardiness::Tender),
    ("dendrobium-nobile", Hardiness::Tender),
    ("cymbidium", Hardiness::HalfHardy),
    ("oncidium", Hardiness::Tender),
    ("cattleya", Hardiness::Tender),
    ("vanda", Hardiness::Tender),
    ("zygopetalum", Hardiness::HalfHardy),
    ("guzmania", Hardiness::Tender),
    ("tillandsia", Hardiness::Tender),
    ("aechmea", Hardiness::Tender),
    ("neoregelia", Hardiness::Tender),
    ("vriesea", Hardiness::Tender),
    ("cryptanthus", Hardiness::Tender),
    ("aeonium", Hardiness::HalfHardy),
    ("pachyphytum-oviferum", Hardiness::HalfHardy),
    ("cotyledon-orbiculata", Hardiness::HalfHardy),
    ("curio-rowleyanus", Hardiness::HalfHardy),
    ("ceropegia-woodii", Hardiness::HalfHardy),
    ("dischidia-ruscifolia", Hardiness::Tender),
    ("euphorbia-milii", Hardiness::HalfHardy),
    ("euphorbia-trigona", Hardiness::Tender),
    ("hylocereus-undatus", Hardiness::Tender),
    ("opuntia-microdasys", Hardiness::HalfHardy),
    ("mammillaria-elongata", Hardiness::HalfHardy),
    ("echinopsis-chamaecereus", Hardiness::HalfHardy),
    ("aloe-juvenna", Hardiness::HalfHardy),
    ("sedum-adolphi", Hardiness::HalfHardy),
    ("echeveria-pulvinata", Hardiness::HalfHardy),
    ("sansevieria-cylindrica", Hardiness::HalfHardy),
    ("rhipsalis-baccifera", Hardiness::Tender),
    ("camellia-japonica", Hardiness::FrostHardy),
    ("gardenia-jasminoides", Hardiness::HalfHardy),
    ("jasminum-sambac", Hardiness::Tender),
    ("bougainvillea", Hardiness::HalfHardy),
    ("dipladenia", Hardiness::HalfHardy),
    ("pelargonium", Hardiness::HalfHardy),
    ("fuchsia", Hardiness::HalfHardy),
    ("petunia", Hardiness::Tender),
    ("hydrangea", Hardiness::Hardy),
    ("azalea", Hardiness::HalfHardy),
    ("clivia", Hardiness::HalfHardy),
    ("sinningia", Hardiness::Tender),
    ("rosa", Hardiness::HalfHardy),
    ("oleander", Hardiness::HalfHardy),
    ("schefflera-actinophylla", Hardiness::Tender),
    ("ficus-microcarpa", Hardiness::Tender),
    ("lavendel", Hardiness::Hardy),
    ("echinacea-purpurea", Hardiness::VeryHardy),
    ("calendula", Hardiness::Hardy),
    ("aloysia-citrodora", Hardiness::HalfHardy),
    ("cymbopogon-citratus", Hardiness::Tender),
    ("fragaria", Hardiness::Hardy),
    ("olea-europaea", Hardiness::HalfHardy),
    ("laurus-nobilis", Hardiness::HalfHardy),
];

/// Arten, bei denen Jungpflanzen deutlich empfindlicher sind als adulte
/// Exemplare (verholzende Kübel- und Mittelmeerpflanzen).
pub static JUVENILE_SENSITIVE: &[&str] = &[
    "jade-plant",
    "portulacaria",
    "calamondin",
    "zitrone",
    "limette",
    "orange",
    "mandarine",
    "kumquat",
    "grapefruit",
    "pomeranze",
    "rosmarin",
    "strelitzia",
    "yucca",
    "cordyline",
    "hibiskus",
    "camellia-japonica",
    "gardenia-jasminoides",
    "bougainvillea",
    "dipladenia",
    "oleander",
    "ficus-microcarpa",
    "olea-europaea",
    "laurus-nobilis",
];

/// Länder mit so großer Klima-Spreizung, dass ein Landeswert nichts taugt:
/// hier fragt die App einmalig die USDA-Zone ab.
pub static ZONE_COUNTRIES: &[&str] = &["US", "CA", "AU", "CN", "RU"];

/// Typische Winterhärtezone je Land (untere Grenze wird verwendet).
/// Grobe, dokumentierte Näherung — bewusst konservativ gewählt.
pub static COUNTRY_ZONES: &[(&str, u8)] = &[
    ("DE", 7),
    ("AT", 7),
    ("CH", 7),
    ("FR", 8),
    ("ES", 9),
    ("IT", 9),
    ("NL", 8),
    ("BE", 8),
    ("GB", 8),
    ("IE", 9),
    ("JP", 8),
    ("KR", 7),
    ("ZA", 9),
    ("NZ", 8),
    ("BR", 10),
    ("AR", 9),
    ("CL", 9),
    ("PE", 10),
    ("MX", 10),
    ("IN", 10),
    ("ID", 11),
    ("SG", 11),
    ("TH", 11),
    ("VN", 11),
    ("PH", 11),
    ("AE", 10),
    ("SA", 10),
    ("EG", 10),
    ("MA", 10),
    ("NG", 11),
    ("KE", 11),
    ("SE", 6),
    ("NO", 6),
    ("FI", 5),
    ("DK", 8),
    ("PL", 6),
    ("CZ", 6),
    ("HU", 6),
    ("RO", 6),
    ("GR", 9),
    ("PT", 9),
    ("TR", 7),
];

/// Frosthärte einer Art (`None` = Art unbekannt, dann wird nicht gewarnt).
pub fn hardiness(key: &str) -> Option<Hardiness> {
    HARDINESS
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, value)| *value)
}

/// Sind Jungpflanzen dieser Art empfindlicher?
pub fn juvenile_sensitive(key: &str) -> bool {
    JUVENILE_SENSITIVE.contains(&key)
}

/// Braucht dieses Land eine USDA-Zone statt des Landeswerts?
pub fn needs_zone(country: &str) -> bool {
    ZONE_COUNTRIES.contains(&country)
}

/// Untere Temperaturgrenze einer USDA-Zone in °C.
pub fn zone_min_temp_c(zone: u8) -> i32 {
    match zone {
        1 => -51,
        2 => -46,
        3 => -40,
        4 => -34,
        5 => -29,
        6 => -23,
        7 => -17,
        8 => -12,
        9 => -7,
        10 => -1,
        11 => 4,
        12 => 10,
        13 => 15,
        // Außerhalb der Skala: konservativ als "kein Frost" behandeln.
        _ => 15,
    }
}

/// Zonenbereich, den die App in den Einstellungen anbietet.
pub const MIN_ZONE: u8 = 3;
pub const MAX_ZONE: u8 = 12;

/// Tiefstwert, den ein Land im Winter typischerweise erreicht.
/// `None` bei Ländern, die eine Zonen-Angabe brauchen (oder unbekannt sind).
pub fn country_min_temp_c(country: &str) -> Option<i32> {
    let code = country.to_uppercase();
    COUNTRY_ZONES
        .iter()
        .find(|(name, _)| *name == code)
        .map(|(_, zone)| zone_min_temp_c(*zone))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;

    #[test]
    fn every_species_has_a_hardiness_entry() {
        for care in catalog::CATALOG {
            assert!(
                hardiness(care.key).is_some(),
                "missing hardiness entry for {}",
                care.key
            );
        }
        // No stale rows for removed species.
        for (key, _) in HARDINESS {
            assert!(catalog::find(key).is_some(), "unknown species {key}");
        }
        assert_eq!(HARDINESS.len(), catalog::CATALOG.len());
    }

    #[test]
    fn juvenile_sensitive_species_exist() {
        for key in JUVENILE_SENSITIVE {
            assert!(catalog::find(key).is_some(), "unknown species {key}");
        }
    }

    #[test]
    fn country_table_is_consistent() {
        // Die App-Liste (SettingsDialog.kt) muss vollständig abgedeckt sein,
        // sonst fehlt für ein wählbares Land jede Frost-Aussage.
        for country in [
            "DE", "AT", "CH", "FR", "ES", "IT", "NL", "BE", "GB", "IE", "JP", "KR", "ZA", "NZ",
            "BR", "AR", "CL", "PE", "MX", "IN", "ID", "SG", "TH", "VN", "PH", "AE", "SA", "EG",
            "MA", "NG", "KE", "SE", "NO", "FI", "DK", "PL", "CZ", "HU", "RO", "GR", "PT", "TR",
        ] {
            assert!(
                country_min_temp_c(country).is_some(),
                "{country} needs a zone entry"
            );
            assert!(!needs_zone(country), "{country} must not need a zone");
        }
        for country in ZONE_COUNTRIES {
            assert!(needs_zone(country));
            assert!(country_min_temp_c(country).is_none());
        }
    }

    #[test]
    fn zones_get_colder_towards_the_poles() {
        assert!(zone_min_temp_c(5) < zone_min_temp_c(7));
        assert!(zone_min_temp_c(7) < zone_min_temp_c(9));
        assert!(zone_min_temp_c(9) < zone_min_temp_c(11));
        // Typische Werte als Anker.
        assert_eq!(zone_min_temp_c(7), -17);
        assert_eq!(zone_min_temp_c(9), -7);
        assert_eq!(zone_min_temp_c(11), 4);
    }

    #[test]
    fn hardiness_bands_are_ordered() {
        assert!(Hardiness::Tender.min_temp_c() > Hardiness::HalfHardy.min_temp_c());
        assert!(Hardiness::HalfHardy.min_temp_c() > Hardiness::FrostHardy.min_temp_c());
        assert!(Hardiness::FrostHardy.min_temp_c() > Hardiness::Hardy.min_temp_c());
        assert!(Hardiness::Hardy.min_temp_c() > Hardiness::VeryHardy.min_temp_c());
        // Tropische Zimmerpflanzen vertragen keinen Frost.
        assert_eq!(hardiness("monstera"), Some(Hardiness::Tender));
        assert_eq!(hardiness("sempervivum"), Some(Hardiness::VeryHardy));
        assert_eq!(hardiness("unbekannt"), None);
    }
}
