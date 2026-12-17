//! Growth form for the 26 individually researched species. The 75 `grow()`
//! entries carry their form in `en.rs`; this table completes the mapping so
//! every one of the 101 keys can pick shared localized care prose.

use super::GrowthForm;

/// (catalogue key, growth form). Must cover every key whose `en::EnEntry`
/// has `form: None`.
pub(super) static RESEARCHED_FORMS: &[(&str, GrowthForm)] = &[
    ("monstera", GrowthForm::Aroid),
    ("sansevieria", GrowthForm::Succulent),
    ("ficus", GrowthForm::Woody),
    ("pothos", GrowthForm::Aroid),
    ("spider-plant", GrowthForm::Foliage),
    ("cactus", GrowthForm::Cactus),
    ("peace-lily", GrowthForm::Flowering),
    ("aloe", GrowthForm::Succulent),
    ("calathea", GrowthForm::Foliage),
    ("maranta", GrowthForm::Foliage),
    ("fiddle-leaf-fig", GrowthForm::Woody),
    ("dragon-tree", GrowthForm::Woody),
    ("zz-plant", GrowthForm::Succulent),
    ("pilea", GrowthForm::Foliage),
    ("jade-plant", GrowthForm::Succulent),
    ("crassula-swaziensis", GrowthForm::Succulent),
    ("holiday-cactus", GrowthForm::Flowering),
    ("orchid", GrowthForm::Orchid),
    ("boston-fern", GrowthForm::Fern),
    ("weeping-fig", GrowthForm::Woody),
    ("hoya", GrowthForm::Foliage),
    ("african-violet", GrowthForm::Flowering),
    ("cast-iron-plant", GrowthForm::Foliage),
    ("tradescantia", GrowthForm::Foliage),
    ("syngonium", GrowthForm::Aroid),
    ("parlor-palm", GrowthForm::Palm),
];
