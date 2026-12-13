//! Researched care catalogue for the built-in plant species.
//!
//! Watering/fertilizing intervals, water quality and health signs are
//! synthesised from horticultural extension sources (RHS, New York Botanical
//! Garden, Iowa State, Clemson, Wisconsin/Colorado Extension, The Spruce,
//! Scotts Miracle-Gro). Values are starting points, always user-overridable.
//!
//! Country + month influence the recommendation: the hemisphere flips the
//! seasons, and a monthly heat index shortens the interval when it is hot.

use crate::model::{LightLevel, Season};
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
}

/// The eight entries the app already knows.
pub static CATALOG: &[SpeciesCare] = &[
    SpeciesCare {
        key: "monstera",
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
        care_notes: "Hell, aber keine direkte Sonne. Erst giessen, wenn die oberen 2-3 cm Erde trocken sind; dann gruendlich waessern und Staunaesse vermeiden. Im Winter deutlich seltener. Blaetter regelmaessig abwischen. Waehrend des Wachstums alle 2 Wochen haelbftig duengen.",
        health_signs: "Haengende oder eingerollte Blaetter = Durst; gelbe untere Blaetter bei feuchter Erde = zu viel Wasser; braune Spitzen = trockene Luft oder Salzrueckstaende; neue Blaetter ohne Schlitze = zu wenig Licht.",
    },
    SpeciesCare {
        key: "sansevieria",
        display_name: "Bogenhanf",
        botanical_name: "Dracaena trifasciata (frueher Sansevieria)",
        aliases: &["Sansevieria", "Schwiegermutterzunge", "Snake Plant", "Dracaena trifasciata"],
        light: LightLevel::Low,
        watering_interval_days: 21,
        amount_ml: 200,
        summer_multiplier: 0.8,
        winter_multiplier: 1.9,
        fertilizer_interval_days: Some(60),
        water_quality: WaterQuality::Distilled,
        care_notes: "Erst giessen, wenn das Substrat komplett durchgetrocknet ist; kein Wasser in der Blattrosette stehen lassen (Faeulnis). Vertraegt trockene Luft und wenig Licht. Im Winter nur alle 4-8 Wochen. Als Dracaena fluoridempfindlich: destilliertes Wasser oder Regenwasser verwenden. Nur in der Wachstumszeit duengen, halbe Dosis.",
        health_signs: "Weiche, gelbe oder umknickende Blaetter = Ueberwaesserung/Wurzelfaeule; runzelige, eingerollte Blaetter = Durst; braune Spitzen = unregelmaessiges Giessen, Leitungswasser oder zu viel Duenger.",
    },
    SpeciesCare {
        key: "ficus",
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
        care_notes: "Gleichmaessig leicht feucht halten, aber nicht nass: vor dem naechsten Giessen die oberen 2-3 cm antrocknen lassen. Hell-indirekt, vor Kaelte und Zugluft schuetzen. Blaetter gelegentlich feucht abwischen. Im Winter alle 2-3 Wochen giessen und nicht duengen. Milchsaft reizt die Haut und ist fuer Haustiere giftig.",
        health_signs: "Gelbe Blaetter bei nasser Erde = zu viel Wasser; Blattabwurf = zu wenig Licht, Kaelte oder Zugluft; eingerollte Blaetter = Durst; matte Blaetter = Staub oder Lichtmangel.",
    },
    SpeciesCare {
        key: "pothos",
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
        care_notes: "Obere 1-2 cm Erde antrocknen lassen, dann gruendlich giessen; vertraegt gelegentliches Vergessen. Hell bis halbschattig, keine direkte Mittagssonne. Im Winter seltener. Alle 4-8 Wochen schwach duengen. Fuer Haustiere giftig.",
        health_signs: "Gelbe Blaetter bei feuchter Erde = Ueberwaesserung; knusprig-braune Blaetter = zu trocken oder zu viel Sonne; blasse, kleine Blaetter = Naehrstoffmangel; schwarze, weiche Stiele = Wurzelfaeule.",
    },
    SpeciesCare {
        key: "spider-plant",
        display_name: "Gruenlilie",
        botanical_name: "Chlorophytum comosum",
        aliases: &["Grünlilie", "Spider Plant", "Chlorophytum", "Fliegender Hollaender"],
        light: LightLevel::Indirect,
        watering_interval_days: 7,
        amount_ml: 200,
        summer_multiplier: 0.8,
        winter_multiplier: 1.6,
        fertilizer_interval_days: Some(30),
        water_quality: WaterQuality::Distilled,
        care_notes: "Nur destilliertes Wasser oder Regenwasser: Fluorid/Chlor aus Leitungswasser verursacht braune Blattspitzen. Gleichmaessig leicht feucht halten, im Winter etwas trockener. Bildet an Auslaeufern Kindel. Nur schwach duengen - zu viel Duenger verursacht ebenfalls braune Spitzen.",
        health_signs: "Braune Spitzen = Leitungswasser, trockene Heizungsluft oder zu viel Duenger; blasse/schlaffe Blaetter = Durst; gelbe, matschige Blaetter = Staunaesse; braune Streifen im Winter = zu viel Wasser waehrend der Ruhephase.",
    },
    SpeciesCare {
        key: "cactus",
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
        care_notes: "Nur giessen, wenn das Substrat voellig trocken ist; dann durchdringend waessern und vollstaendig abtrocknen lassen. Vollsonnig. Winterruhe von Oktober bis Februar: fast kein Wasser und kein Duenger. 1-2x in der Wachstumszeit mit Kaktusduenger.",
        health_signs: "Weiche, glasige oder schwarze Stellen = Faeule durch zu viel Wasser; geschrumpfte, eingefallene Haut = Durst; blasses, langgezogenes Wachstum (Vergeilen) = zu wenig Licht.",
    },
    SpeciesCare {
        key: "peace-lily",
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
        care_notes: "Gefiltertes oder destilliertes Wasser verwenden - Fluorid/Chlor verursacht braune Blattspitzen. Gleichmaessig feucht halten, hohe Luftfeuchte, keine direkte Sonne. Die weissen 'Blueten' sind Hochblaetter. Alle 6 Wochen schwach duengen, im Winter gar nicht.",
        health_signs: "Dramatisch haengende Blaetter = akuter Durst (erholt sich schnell nach dem Giessen); braune Spitzen = Leitungswasser oder zu viel Duenger; gelbe Blaetter = Staunaesse; keine Blueten = zu wenig Licht.",
    },
    SpeciesCare {
        key: "aloe",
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
        care_notes: "Substrat zwischen den Gaben komplett durchtrocknen lassen, dann gruendlich waessern. Sehr hell bis sonnig, nicht unter 10 C. Winterruhe: fast kein Wasser, nicht duengen. Hoechstens 1-2x pro Jahr im Fruehjahr/Sommer mit Sukkulentenduenger.",
        health_signs: "Matschige, glasige Blaetter = Ueberwaesserung; duenne, eingefallene Blaetter = Durst; roetlich-braune Verfaerbung = zu viel Sonne oder Trockenstress; braune Spitzen = unregelmaessiges Giessen.",
    },
];

pub fn find(key: &str) -> Option<&'static SpeciesCare> {
    CATALOG.iter().find(|entry| entry.key == key)
}

/// Prefix/substring suggestions over the display name, botanical name and
/// aliases (case-insensitive). Used for the "add plant" autocomplete.
pub fn suggest(query: &str) -> Vec<&'static SpeciesCare> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return CATALOG.iter().collect();
    }
    let mut matches: Vec<&'static SpeciesCare> = CATALOG
        .iter()
        .filter(|entry| {
            let mut names = vec![entry.display_name, entry.botanical_name, entry.key];
            names.extend_from_slice(entry.aliases);
            names
                .iter()
                .any(|name| name.to_lowercase().contains(&needle))
        })
        .collect();
    matches.sort_by_key(|entry| {
        let name = entry.display_name.to_lowercase();
        if name.starts_with(&needle) {
            0
        } else {
            1
        }
    });
    matches
}

/// Country/climate context. Country is an ISO 3166-1 alpha-2 code supplied by
/// the platform locale (no GPS permission needed), month is 1-12.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Climate {
    pub country: String,
    pub month: u32,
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

    /// 0.0 (cool) .. 1.0 (hot). Peaks in the local summer.
    pub fn heat_index(&self) -> f64 {
        let peak = match self.hemisphere() {
            Hemisphere::North => 7.0,
            Hemisphere::South => 1.0,
        };
        let amplitude = match self.band() {
            ClimateBand::Temperate => 1.0,
            ClimateBand::Arid => 1.15,
            ClimateBand::Tropical => 0.25,
        };
        let wave = 0.5 + 0.5 * ((self.month as f64 - peak) * std::f64::consts::PI / 6.0).cos();
        (wave * amplitude).clamp(0.0, 1.0)
    }

    /// Hot weather shortens the interval (water more often).
    pub fn heat_factor(&self) -> f64 {
        let amplitude = match self.band() {
            ClimateBand::Temperate => 0.25,
            ClimateBand::Arid => 0.30,
            ClimateBand::Tropical => 0.08,
        };
        1.0 - amplitude * self.heat_index()
    }

    /// Interval for the current country + month, including season and heat.
    pub fn effective_interval(&self, care: &SpeciesCare) -> u32 {
        self.effective_interval_at(care, self.month)
    }

    pub fn effective_interval_at(&self, care: &SpeciesCare, month: u32) -> u32 {
        let season_factor = match Season::for_month_in(month, self.hemisphere()) {
            Season::Summer => care.summer_multiplier,
            Season::Winter => care.winter_multiplier,
            _ => 1.0,
        };
        let heat = 1.0
            - match self.band() {
                ClimateBand::Temperate => 0.25,
                ClimateBand::Arid => 0.30,
                ClimateBand::Tropical => 0.08,
            } * self.heat_index_at(month);
        let days = care.watering_interval_days as f64 * season_factor * heat;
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
    fn catalogue_covers_the_eight_known_species() {
        assert_eq!(CATALOG.len(), 8);
        assert!(find("sansevieria").is_some());
        assert!(find("unknown").is_none());
    }

    #[test]
    fn suggestions_include_aliases() {
        let results = suggest("bogen");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].key, "sansevieria");
        assert!(suggest("snake").iter().any(|c| c.key == "sansevieria"));
        assert_eq!(suggest("").len(), 8);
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
    fn fluoride_sensitive_species_are_marked() {
        for key in ["sansevieria", "spider-plant", "peace-lily"] {
            assert_eq!(find(key).unwrap().water_quality, WaterQuality::Distilled);
        }
        assert_eq!(find("monstera").unwrap().water_quality, WaterQuality::Tap);
    }
}
