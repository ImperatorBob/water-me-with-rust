//! Platform-independent core of Water Me.
//!
//! This crate deliberately has no UI, no async runtime and no OS-specific
//! dependencies, so it can be embedded in Android apps through a thin FFI
//! layer (e.g. UniFFI) as well as in the `water-me` CLI.

pub mod backup;
pub mod calendar;
pub mod catalog;
pub mod cloud;
pub mod collection;
pub mod crypto;
pub mod diary;
pub mod error;
pub mod model;
pub mod remote;
pub mod store;
pub mod symptom;
pub mod sync;
pub mod trend;
pub mod warnings;
pub mod watering;

pub use error::{Error, Result};
pub use model::{
    DiaryPhoto, DuePlant, DueSpecialCare, EventId, EventSource, LightLevel, Plant, PlantId,
    PlantLocation, PotMaterial, Season, SeasonalFactor, Settings, SpecialCareKind, SpecialCareTask,
    SpeciesProfile, Substrate, UnitSystem, WateringEvent, WateringMethod, WateringSchedule,
};
pub use remote::{DropboxProvider, GoogleDriveProvider, OneDriveProvider};
pub use store::Store;
