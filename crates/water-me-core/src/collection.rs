//! Collection overview (#20): statistics across all active plants and a
//! spreadsheet-friendly CSV export. Both are pure read-only views over the
//! existing store data; nothing here changes a plant or triggers a sync.

use crate::calendar;
use crate::error::Result;
use crate::store::Store;
use chrono::{DateTime, Datelike, Utc};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn round_money(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Statistics JSON for the collection overview dialog. The Kotlin UI only
/// formats these numbers (no care formula or aggregation is rebuilt there).
pub fn stats(store: &Store, now: DateTime<Utc>) -> Result<Value> {
    let plants = store.plants(false)?;
    let all_plants = store.all_plants()?;
    let events = store.all_events()?;
    let settings = store.settings()?;
    let paused = store.active_care_pause(now)?.is_some();

    let mut rooms: BTreeMap<String, usize> = BTreeMap::new();
    let mut tags: BTreeMap<String, usize> = BTreeMap::new();
    let mut species: BTreeMap<String, usize> = BTreeMap::new();
    let mut without_room = 0usize;
    let mut indoor = 0usize;
    let mut outdoor_seasonal = 0usize;
    let mut outdoor_year_round = 0usize;
    let mut priced_count = 0usize;
    let mut price_sum = 0.0f64;
    let mut barcodes = 0usize;
    let mut with_location_detail = 0usize;
    let mut with_photos = 0usize;
    let mut with_tags = 0usize;
    let mut with_notes = 0usize;
    let mut oldest_acquired: Option<chrono::NaiveDate> = None;
    let mut newest_acquired: Option<chrono::NaiveDate> = None;

    for plant in &plants {
        let room = plant.room.trim();
        if room.is_empty() {
            without_room += 1;
        } else {
            *rooms.entry(room.to_string()).or_insert(0) += 1;
        }
        match plant.location {
            crate::model::PlantLocation::Indoor => indoor += 1,
            crate::model::PlantLocation::OutdoorSeasonal => outdoor_seasonal += 1,
            crate::model::PlantLocation::OutdoorYearRound => outdoor_year_round += 1,
        }
        if let Some(price) = plant.price.filter(|value| *value > 0.0) {
            priced_count += 1;
            price_sum += price;
        }
        if plant
            .barcode
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
        {
            barcodes += 1;
        }
        if !plant.location_detail.trim().is_empty() {
            with_location_detail += 1;
        }
        if plant
            .photo_path
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty())
        {
            with_photos += 1;
        }
        let mut seen_tags = std::collections::HashSet::new();
        for tag in &plant.tags {
            let tag = tag.trim();
            if tag.is_empty() || !seen_tags.insert(tag.to_lowercase()) {
                continue;
            }
            *tags.entry(tag.to_string()).or_insert(0) += 1;
        }
        if !plant.tags.iter().all(|tag| tag.trim().is_empty()) {
            with_tags += 1;
        }
        if !plant.notes.trim().is_empty() {
            with_notes += 1;
        }
        let label = plant.species_display.trim();
        if !label.is_empty() {
            *species.entry(label.to_string()).or_insert(0) += 1;
        }
        if let Some(date) = plant.acquired_on {
            oldest_acquired = Some(oldest_acquired.map_or(date, |old| old.min(date)));
            newest_acquired = Some(newest_acquired.map_or(date, |new| new.max(date)));
        }
    }

    let rooms_count = rooms.len();
    let mut room_list: Vec<_> = rooms
        .into_iter()
        .map(|(name, count)| json!({ "name": name, "count": count }))
        .collect();
    room_list.sort_by(|a, b| {
        b["count"]
            .as_u64()
            .cmp(&a["count"].as_u64())
            .then_with(|| a["name"].as_str().cmp(&b["name"].as_str()))
    });
    let tag_list: Vec<_> = tags
        .into_iter()
        .map(|(name, count)| json!({ "name": name, "count": count }))
        .collect();
    let mut species_list: Vec<_> = species
        .into_iter()
        .map(|(name, count)| json!({ "name": name, "count": count }))
        .collect();
    species_list.sort_by(|a, b| {
        b["count"]
            .as_u64()
            .cmp(&a["count"].as_u64())
            .then_with(|| a["name"].as_str().cmp(&b["name"].as_str()))
    });

    let due = if paused { Vec::new() } else { store.due(now)? };
    let overdue = due.iter().filter(|item| item.days_overdue > 0).count();
    let special_care_due = if paused {
        0
    } else {
        store.special_care_due(now)?.len()
    };
    let fertilizer_due = if paused {
        0
    } else {
        store.fertilizer_due(now)?.len()
    };

    let mut next_watering = Vec::with_capacity(plants.len());
    for plant in &plants {
        let last = store.last_watered(plant.id)?;
        let climate = store.climate_for(plant, now)?;
        let days = climate.effective_days(&plant.schedule, now.month());
        let due_at = plant.due_at(last, days, now);
        let days_until = (calendar::local_date(due_at) - calendar::local_date(now)).num_days();
        next_watering.push(json!({
            "id": plant.id.to_string(),
            "name": plant.name,
            "due_at": due_at.to_rfc3339(),
            "days_until": days_until,
        }));
    }
    next_watering.sort_by(|a, b| a["due_at"].as_str().cmp(&b["due_at"].as_str()));
    next_watering.truncate(5);

    let total_price = round_money(price_sum);
    let average_price = if priced_count > 0 {
        round_money(price_sum / priced_count as f64)
    } else {
        0.0
    };

    Ok(json!({
        "plants": plants.len(),
        "archived": all_plants.len().saturating_sub(plants.len()),
        "events": events.len(),
        "watering_events": events.iter().filter(|event| event.is_watering() && !event.seeded).count(),
        "rooms": room_list,
        "rooms_count": rooms_count,
        "without_room": without_room,
        "locations": {
            "indoor": indoor,
            "outdoor_seasonal": outdoor_seasonal,
            "outdoor_year_round": outdoor_year_round,
        },
        "due": due.len(),
        "overdue": overdue,
        "fertilizer_due": fertilizer_due,
        "special_care_due": special_care_due,
        "care_pause": paused,
        "next_watering": next_watering,
        "tags": tag_list,
        "with_tags": with_tags,
        "species": species_list,
        "priced_count": priced_count,
        "total_price": total_price,
        "average_price": average_price,
        "barcodes": barcodes,
        "with_location_detail": with_location_detail,
        "with_photos": with_photos,
        "with_notes": with_notes,
        "oldest_acquired_on": oldest_acquired.map(|date| date.to_string()),
        "newest_acquired_on": newest_acquired.map(|date| date.to_string()),
        "extra_fields_enabled": settings.extra_fields_enabled,
    }))
}

fn csv_escape(value: &str) -> String {
    let normalized = value.replace("\r\n", "\n").replace('\r', "\n");
    if normalized.contains(';')
        || normalized.contains('"')
        || normalized.contains('\n')
        || normalized.starts_with(' ')
        || normalized.ends_with(' ')
    {
        format!("\"{}\"", normalized.replace('"', "\"\""))
    } else {
        normalized
    }
}

fn price_cell(price: Option<f64>) -> String {
    match price {
        Some(value) if value > 0.0 && value.is_finite() => format!("{value:.2}").replace('.', ","),
        _ => String::new(),
    }
}

/// Spreadsheet-friendly CSV export of all active plants: UTF-8 BOM for Excel,
/// semicolon separator (German/European locale default), CRLF line endings,
/// RFC-4180-style quoting and a decimal comma for prices.
pub fn plants_csv(store: &Store, now: DateTime<Utc>) -> Result<String> {
    let plants = store.plants(false)?;
    let headers = [
        "id",
        "name",
        "species",
        "room",
        "location",
        "location_detail",
        "light",
        "barcode",
        "price",
        "acquired_on",
        "tags",
        "notes",
        "care_notes",
        "pot_diameter_cm",
        "pot_height_cm",
        "pot_material",
        "drainage",
        "substrate",
        "interval_days",
        "base_interval_days",
        "amount_ml",
        "fertilizer_interval_days",
        "last_watered_at",
        "last_fertilized_at",
        "next_watering_at",
    ];
    let mut out = String::from("\u{feff}");
    out.push_str(&headers.join(";"));
    out.push_str("\r\n");
    for plant in plants {
        let last = store.last_watered(plant.id)?;
        let last_fed = store.last_fertilized(plant.id)?;
        let climate = store.climate_for(&plant, now)?;
        let days = climate.effective_days(&plant.schedule, now.month());
        let next_due = plant.due_at(last, days, now);
        let fields = [
            plant.id.to_string(),
            plant.name.clone(),
            plant.species_display.clone(),
            plant.room.clone(),
            plant.location.as_str().to_string(),
            plant.location_detail.clone(),
            plant.light.as_str().to_string(),
            plant.barcode.clone().unwrap_or_default(),
            price_cell(plant.price),
            plant
                .acquired_on
                .map(|date| date.to_string())
                .unwrap_or_default(),
            plant.tags.join(", "),
            plant.notes.clone(),
            plant.care_notes.clone(),
            plant
                .pot_size_cm
                .map(|value| value.to_string())
                .unwrap_or_default(),
            plant
                .pot_height_cm
                .map(|value| value.to_string())
                .unwrap_or_default(),
            plant
                .pot_material
                .map(|value| value.as_str().to_string())
                .unwrap_or_default(),
            plant
                .drainage
                .map(|value| if value { "yes" } else { "no" }.to_string())
                .unwrap_or_default(),
            plant
                .substrate
                .map(|value| value.as_str().to_string())
                .unwrap_or_default(),
            plant.schedule.interval_days.to_string(),
            plant
                .schedule
                .base_interval_days
                .map(|value| value.to_string())
                .unwrap_or_default(),
            plant.schedule.amount_ml.to_string(),
            plant
                .fertilizer_interval_days
                .map(|value| value.to_string())
                .unwrap_or_default(),
            last.map(|t| calendar::local_date(t).to_string())
                .unwrap_or_default(),
            last_fed
                .map(|t| calendar::local_date(t).to_string())
                .unwrap_or_default(),
            calendar::local_date(next_due).to_string(),
        ];
        out.push_str(
            &fields
                .iter()
                .map(|value| csv_escape(value))
                .collect::<Vec<_>>()
                .join(";"),
        );
        out.push_str("\r\n");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Plant;
    use chrono::TimeZone;

    #[test]
    fn stats_summarize_collection_and_csv_is_spreadsheet_safe() {
        let store = Store::in_memory().unwrap();
        let now = Utc.with_ymd_and_hms(2026, 6, 15, 12, 0, 0).unwrap();

        let mut a = Plant::new("Monstera");
        a.room = "Wohnzimmer".into();
        a.location_detail = "Regal am Fenster".into();
        a.barcode = Some("WM-12345678".into());
        a.price = Some(12.5);
        a.acquired_on = Some(chrono::NaiveDate::from_ymd_opt(2024, 5, 1).unwrap());
        a.tags = vec!["Blattpflanze".into(), "Geschenk".into()];
        a.notes = "Mag \"Halbschatten\"; nicht zu nass".into();
        a.care_notes = "Alle 7 Tage gießen.".into();
        a.schedule.interval_days = 7;
        a.schedule.base_interval_days = Some(7);
        store.upsert_plant(&a).unwrap();

        let mut b = Plant::new("Bogenhanf");
        b.room = "Schlafzimmer".into();
        b.price = Some(7.25);
        b.tags = vec!["Blattpflanze".into()];
        b.schedule.interval_days = 14;
        b.schedule.base_interval_days = Some(14);
        store.upsert_plant(&b).unwrap();

        let stats = stats(&store, now).unwrap();
        assert_eq!(stats["plants"], 2);
        assert_eq!(stats["rooms_count"], 2);
        assert_eq!(stats["priced_count"], 2);
        assert_eq!(stats["total_price"], 19.75);
        assert_eq!(stats["average_price"], 9.88);
        assert_eq!(stats["barcodes"], 1);
        assert_eq!(stats["with_location_detail"], 1);
        assert_eq!(stats["with_tags"], 2);
        assert_eq!(stats["tags"].as_array().unwrap().len(), 2);
        assert_eq!(stats["oldest_acquired_on"], "2024-05-01");
        assert_eq!(stats["next_watering"].as_array().unwrap().len(), 2);
        assert_eq!(stats["extra_fields_enabled"], false);

        let csv = plants_csv(&store, now).unwrap();
        assert!(csv.starts_with('\u{feff}'));
        assert!(csv.contains(
            "id;name;species;room;location;location_detail;light;barcode;price;acquired_on"
        ));
        assert!(csv.contains("Monstera"));
        assert!(csv.contains("Regal am Fenster"));
        assert!(csv.contains("12,50"));
        assert!(csv.contains("7,25"));
        // Semicolon, quotes and leading/trailing spaces are RFC-4180 quoted.
        assert!(csv.contains("\"Mag \"\"Halbschatten\"\"; nicht zu nass\""));
        assert!(csv.ends_with("\r\n"));
    }
}
