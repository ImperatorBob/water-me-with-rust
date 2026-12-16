//! Standortwarnungen: „Diese Art übersteht den Winter hier nicht."
//!
//! Grundlage sind die Frostbänder aus [`crate::catalog::hardiness`]. Gewarnt
//! wird **nur** für ganzjährig draußen stehende Pflanzen — wer seine Pflanze im
//! Winter hereinholt, braucht keinen Frosthinweis. Fehlt für ein Land eine
//! belastbare Zone (USA, Kanada, Australien, China, Russland), sagt die App das
//! offen, statt zu raten.
//!
//! Die Warnung ist ein Hinweis, kein Verbot: Mikroklima (Hauswand,
//! Dachüberstand), Topfgröße und Schneelage entscheiden mit. Die UI zeigt sie
//! als Karte mit „Trotzdem draußen lassen".

use serde::{Deserialize, Serialize};

use crate::catalog::hardiness::{self, Hardiness};
use crate::model::PlantLocation;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WarningKind {
    /// Die Art übersteht die typische Winterkälte des Landes nicht.
    FrostRisk,
    /// Grenzwertig: adult okay, als Jungpflanze zu empfindlich.
    JuvenileRisk,
    /// Für dieses Land fehlt die Zonenangabe (US/CA/AU/CN/RU).
    ZoneMissing,
}

impl WarningKind {
    pub fn as_str(self) -> &'static str {
        match self {
            WarningKind::FrostRisk => "frost_risk",
            WarningKind::JuvenileRisk => "juvenile_risk",
            WarningKind::ZoneMissing => "zone_missing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutdoorWarning {
    pub kind: WarningKind,
    /// Frostgrenze der adulten Art in °C (untere Bandgrenze).
    pub species_min_temp_c: i32,
    /// Frostgrenze als Jungpflanze (nur bei `juvenile_sensitive` Arten).
    pub juvenile_min_temp_c: Option<i32>,
    /// Typischer Winterwert des Landes; `None` = Zone fehlt.
    pub country_min_temp_c: Option<i32>,
    pub hardiness: Hardiness,
}

/// Alter der Pflanze in Jahren, wenn das Anschaffungsdatum bekannt ist.
pub fn age_years(acquired_on: Option<chrono::NaiveDate>, now: chrono::NaiveDate) -> Option<f64> {
    let acquired = acquired_on?;
    let days = (now - acquired).num_days();
    Some(days as f64 / 365.25)
}

/// Prüft eine Pflanze an ihrem Standort. `zone` ist die USDA-Zone aus den
/// Einstellungen (nur für die Länder nötig, die eine brauchen).
pub fn outdoor_warning(
    country: &str,
    zone: Option<u8>,
    location: PlantLocation,
    species_key: Option<&str>,
    age_years: Option<f64>,
) -> Option<OutdoorWarning> {
    if !location.is_year_round_outdoor() {
        return None;
    }
    let key = species_key?;
    let band = hardiness::hardiness(key)?;
    let adult = band.min_temp_c();
    let juvenile_sensitive = hardiness::juvenile_sensitive(key);
    let still_young = age_years.map_or(true, |years| years < hardiness::JUVENILE_YEARS);
    let juvenile_min =
        (juvenile_sensitive && still_young).then_some(adult + hardiness::JUVENILE_OFFSET_C);

    let country_min = country_min_temp(country, zone);
    match country_min {
        None => Some(OutdoorWarning {
            kind: WarningKind::ZoneMissing,
            species_min_temp_c: adult,
            juvenile_min_temp_c: juvenile_min,
            country_min_temp_c: None,
            hardiness: band,
        }),
        Some(coldest) if adult > coldest => Some(OutdoorWarning {
            kind: WarningKind::FrostRisk,
            species_min_temp_c: adult,
            juvenile_min_temp_c: juvenile_min,
            country_min_temp_c: Some(coldest),
            hardiness: band,
        }),
        Some(coldest) => match juvenile_min {
            Some(min) if min > coldest => Some(OutdoorWarning {
                kind: WarningKind::JuvenileRisk,
                species_min_temp_c: adult,
                juvenile_min_temp_c: Some(min),
                country_min_temp_c: Some(coldest),
                hardiness: band,
            }),
            _ => None,
        },
    }
}

/// Typischer Winterwert des Landes (untere Grenze der Zone).
pub fn country_min_temp(country: &str, zone: Option<u8>) -> Option<i32> {
    if hardiness::needs_zone(country) {
        return zone.map(hardiness::zone_min_temp_c);
    }
    hardiness::country_min_temp_c(country)
}

/// Kurztext für Logs/Tests.
pub fn describe(warning: &OutdoorWarning) -> String {
    match warning.kind {
        WarningKind::FrostRisk => format!(
            "nicht winterhart: Art bis {} °C, Land bis {} °C",
            warning.species_min_temp_c,
            warning.country_min_temp_c.unwrap_or(0)
        ),
        WarningKind::JuvenileRisk => format!(
            "Jungpflanze empfindlich: bis {} °C, Land bis {} °C",
            warning.juvenile_min_temp_c.unwrap_or(0),
            warning.country_min_temp_c.unwrap_or(0)
        ),
        WarningKind::ZoneMissing => format!(
            "Winterhärtezone fehlt (Art bis {} °C)",
            warning.species_min_temp_c
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::PlantLocation;

    #[test]
    fn tropical_houseplant_warns_in_germany() {
        let warning = outdoor_warning(
            "DE",
            None,
            PlantLocation::OutdoorYearRound,
            Some("monstera"),
            None,
        )
        .expect("monstera is not frost hardy");
        assert_eq!(warning.kind, WarningKind::FrostRisk);
        assert_eq!(warning.species_min_temp_c, 2);
        assert_eq!(warning.country_min_temp_c, Some(-17));
    }

    #[test]
    fn indoor_and_seasonal_plants_are_never_warned() {
        for location in [PlantLocation::Indoor, PlantLocation::OutdoorSeasonal] {
            assert!(outdoor_warning("DE", None, location, Some("monstera"), None).is_none());
        }
    }

    #[test]
    fn hardy_plant_in_mild_country_is_fine() {
        // Sempervivum (bis −30 °C) in Spanien (Zone 9, −7 °C).
        assert!(outdoor_warning(
            "ES",
            None,
            PlantLocation::OutdoorYearRound,
            Some("sempervivum"),
            None
        )
        .is_none());
        // Mint in Finland is still fine (−30 vs. zone 5 −29).
        assert!(outdoor_warning(
            "FI",
            None,
            PlantLocation::OutdoorYearRound,
            Some("minze"),
            None
        )
        .is_none());
    }

    #[test]
    fn rosemary_is_borderline_for_young_plants() {
        // Rosmarin: adult bis −10 °C, in Deutschland bis −17 °C -> harte Warnung.
        let warning = outdoor_warning(
            "DE",
            None,
            PlantLocation::OutdoorYearRound,
            Some("rosmarin"),
            None,
        )
        .unwrap();
        assert_eq!(warning.kind, WarningKind::FrostRisk);
        // In Italien (Zone 9, −7 °C) überlebt der adulte Strauch, die
        // Jungpflanze (bis −6 °C) aber nicht.
        let young = outdoor_warning(
            "IT",
            None,
            PlantLocation::OutdoorYearRound,
            Some("rosmarin"),
            Some(0.5),
        )
        .unwrap();
        assert_eq!(young.kind, WarningKind::JuvenileRisk);
        assert_eq!(young.juvenile_min_temp_c, Some(-6));
        // Ein alter Strauch ist dort unkritisch.
        assert!(outdoor_warning(
            "IT",
            None,
            PlantLocation::OutdoorYearRound,
            Some("rosmarin"),
            Some(6.0)
        )
        .is_none());
    }

    #[test]
    fn zone_countries_ask_for_the_zone_instead_of_guessing() {
        for country in ["US", "CA", "AU", "CN", "RU"] {
            let warning = outdoor_warning(
                country,
                None,
                PlantLocation::OutdoorYearRound,
                Some("monstera"),
                None,
            )
            .unwrap();
            assert_eq!(warning.kind, WarningKind::ZoneMissing);
            assert!(warning.country_min_temp_c.is_none());
        }
        // With a zone the real comparison happens: zone 10 (−1 °C) is still
        // too cold for a monstera (2 °C).
        let zoned = outdoor_warning(
            "US",
            Some(10),
            PlantLocation::OutdoorYearRound,
            Some("monstera"),
            None,
        )
        .unwrap();
        assert_eq!(zoned.kind, WarningKind::FrostRisk);
        assert_eq!(zoned.country_min_temp_c, Some(-1));
    }

    #[test]
    fn unknown_species_never_warns() {
        assert!(outdoor_warning(
            "DE",
            None,
            PlantLocation::OutdoorYearRound,
            Some("gibt-es-nicht"),
            None
        )
        .is_none());
        assert!(outdoor_warning("DE", None, PlantLocation::OutdoorYearRound, None, None).is_none());
    }

    #[test]
    fn age_is_derived_from_the_acquired_date() {
        let acquired = chrono::NaiveDate::from_ymd_opt(2020, 5, 1).unwrap();
        let now = chrono::NaiveDate::from_ymd_opt(2026, 5, 1).unwrap();
        let age = age_years(Some(acquired), now).unwrap();
        assert!(
            (age - 6.0).abs() < 0.01,
            "acquired 2020 -> about 6 years, got {age}"
        );
        assert_eq!(age_years(None, now), None);
    }
}
