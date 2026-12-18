//! Special Care task defaults and localized task texts.
//!
//! Which non-watering tasks make sense per species/growth form is researched
//! from the existing care notes and horticultural guidance; see
//! `docs/PLANT_CARE_RESEARCH.md`. Intervals are reminder defaults only and
//! every task is user-overridable in the app. Only text is localized here;
//! the task kinds/intervals are language-independent.

use crate::model::{Season, SeasonalFactor, SpecialCareKind, SpecialCareTask};

use super::{growth_form, GrowthForm, Language, SpeciesCare};

fn factors(summer: f64, winter: f64) -> Vec<SeasonalFactor> {
    // (kept near the templates so the four-season shape stays in one place)
    vec![
        SeasonalFactor {
            season: Season::Spring,
            interval_multiplier: 1.0,
        },
        SeasonalFactor {
            season: Season::Summer,
            interval_multiplier: summer,
        },
        SeasonalFactor {
            season: Season::Autumn,
            interval_multiplier: 1.0,
        },
        SeasonalFactor {
            season: Season::Winter,
            interval_multiplier: winter,
        },
    ]
}

struct Template {
    kind: SpecialCareKind,
    days: u32,
    summer: f64,
    winter: f64,
}

const fn t(kind: SpecialCareKind, days: u32, summer: f64, winter: f64) -> Template {
    Template {
        kind,
        days,
        summer,
        winter,
    }
}

fn set_task(tasks: &mut Vec<Template>, template: Template) {
    if let Some(existing) = tasks.iter_mut().find(|item| item.kind == template.kind) {
        *existing = template;
    } else {
        tasks.push(template);
    }
}

fn remove_task(tasks: &mut Vec<Template>, kind: SpecialCareKind) {
    tasks.retain(|item| item.kind != kind);
}

/// Conservative per-growth-form reminder templates. Only tasks explicitly
/// supported by the researched care notes (or general horticultural guidance
/// documented in the research file) are included.
fn templates_for(form: GrowthForm) -> Vec<Template> {
    match form {
        GrowthForm::Foliage => vec![
            t(SpecialCareKind::LeafCleaning, 21, 1.0, 1.5),
            t(SpecialCareKind::Rotating, 14, 1.0, 1.0),
            t(SpecialCareKind::PestControl, 30, 0.85, 1.15),
        ],
        GrowthForm::Aroid => vec![
            t(SpecialCareKind::LeafCleaning, 14, 1.0, 1.4),
            t(SpecialCareKind::Misting, 7, 1.0, 0.7),
            t(SpecialCareKind::PestControl, 30, 0.85, 1.15),
        ],
        GrowthForm::Succulent => vec![
            t(SpecialCareKind::Rotating, 21, 1.0, 1.0),
            t(SpecialCareKind::PestControl, 30, 0.85, 1.15),
        ],
        GrowthForm::Cactus => vec![
            t(SpecialCareKind::Rotating, 21, 1.0, 1.0),
            t(SpecialCareKind::PestControl, 30, 0.85, 1.15),
        ],
        GrowthForm::Carnivorous => Vec::new(),
        GrowthForm::Herb => vec![
            t(SpecialCareKind::Pruning, 10, 0.8, 1.4),
            t(SpecialCareKind::PestControl, 14, 0.85, 1.15),
        ],
        GrowthForm::Vegetable => vec![
            t(SpecialCareKind::Pruning, 14, 0.85, 1.5),
            t(SpecialCareKind::PestControl, 7, 0.85, 1.15),
        ],
        GrowthForm::Bulb => vec![t(SpecialCareKind::PestControl, 14, 0.85, 1.15)],
        GrowthForm::Citrus => vec![
            t(SpecialCareKind::LeafCleaning, 21, 1.0, 1.5),
            t(SpecialCareKind::PestControl, 14, 0.85, 1.15),
            t(SpecialCareKind::Pruning, 30, 0.85, 1.5),
        ],
        GrowthForm::Fern => vec![
            t(SpecialCareKind::Misting, 3, 1.0, 0.7),
            t(SpecialCareKind::Pruning, 30, 0.85, 1.5),
        ],
        GrowthForm::Palm => vec![
            t(SpecialCareKind::Misting, 14, 1.0, 0.7),
            t(SpecialCareKind::PestControl, 14, 0.85, 1.15),
        ],
        GrowthForm::Orchid => vec![
            t(SpecialCareKind::Pruning, 14, 0.9, 1.2),
            t(SpecialCareKind::PestControl, 30, 0.85, 1.15),
        ],
        GrowthForm::Flowering => vec![
            t(SpecialCareKind::Pruning, 14, 1.0, 1.2),
            t(SpecialCareKind::Rotating, 14, 1.0, 1.0),
        ],
        GrowthForm::Woody => vec![
            t(SpecialCareKind::LeafCleaning, 14, 1.0, 1.5),
            t(SpecialCareKind::PestControl, 30, 0.85, 1.15),
        ],
    }
}

/// Species-specific refinements backed by the species care notes.
fn apply_species_overrides(key: &str, tasks: &mut Vec<Template>) {
    match key {
        "sansevieria" => {
            set_task(tasks, t(SpecialCareKind::LeafCleaning, 30, 1.0, 1.5));
        }
        "ficus" => {
            set_task(tasks, t(SpecialCareKind::LeafCleaning, 14, 1.0, 1.5));
        }
        "fiddle-leaf-fig" => {
            set_task(tasks, t(SpecialCareKind::LeafCleaning, 14, 1.0, 1.5));
        }
        "weeping-fig" => {
            set_task(tasks, t(SpecialCareKind::LeafCleaning, 14, 1.0, 1.5));
            set_task(tasks, t(SpecialCareKind::PestControl, 14, 0.85, 1.15));
        }
        "dragon-tree" => {
            set_task(tasks, t(SpecialCareKind::LeafCleaning, 21, 1.0, 1.5));
        }
        "crassula-swaziensis" => {
            set_task(tasks, t(SpecialCareKind::PestControl, 14, 0.85, 1.15));
        }
        "hoya" => {
            set_task(tasks, t(SpecialCareKind::PestControl, 14, 0.85, 1.15));
        }
        "tradescantia" => {
            set_task(tasks, t(SpecialCareKind::Pruning, 14, 0.85, 1.4));
        }
        "syngonium" => {
            set_task(tasks, t(SpecialCareKind::Pruning, 14, 0.85, 1.4));
        }
        "calathea" | "maranta" => {
            set_task(tasks, t(SpecialCareKind::Misting, 5, 1.0, 0.7));
        }
        "pilea" => {
            set_task(tasks, t(SpecialCareKind::Rotating, 7, 1.0, 1.0));
        }
        "peace-lily" => {
            set_task(tasks, t(SpecialCareKind::Misting, 7, 1.0, 0.7));
            remove_task(tasks, SpecialCareKind::Rotating);
        }
        _ => {}
    }
}

/// Default special-care tasks for a species. Used when adding a plant and by
/// the schema migration for existing plants. Deterministic ids keep synced
/// devices from generating different task ids.
pub fn default_tasks(care: &SpeciesCare) -> Vec<SpecialCareTask> {
    let Some(form) = growth_form(care.key) else {
        return Vec::new();
    };
    let mut templates = templates_for(form);
    apply_species_overrides(care.key, &mut templates);
    templates
        .into_iter()
        .map(|template| {
            SpecialCareTask::new(
                SpecialCareTask::default_id(template.kind),
                template.kind,
                template.days,
                factors(template.summer, template.winter),
            )
        })
        .collect()
}

/// Seasonal factors for a built-in task added manually in the edit dialog.
/// Custom tasks start without automatic seasonal adjustment.
pub fn default_task_factors(kind: SpecialCareKind) -> Vec<SeasonalFactor> {
    match kind {
        SpecialCareKind::LeafCleaning => factors(1.0, 1.5),
        SpecialCareKind::Misting => factors(1.0, 0.7),
        SpecialCareKind::Pruning => factors(0.85, 1.5),
        SpecialCareKind::PestControl => factors(0.85, 1.15),
        SpecialCareKind::Fertilize
        | SpecialCareKind::Rotating
        | SpecialCareKind::Repotting
        | SpecialCareKind::Custom => Vec::new(),
    }
}

struct CareText {
    title: &'static str,
    instructions: &'static str,
}

fn text(kind: SpecialCareKind, language: Language) -> CareText {
    let effective = match language {
        Language::UiOnly(_) => Language::En,
        other => other,
    };
    match effective {
        Language::De => match kind {
            SpecialCareKind::Fertilize => CareText {
                title: "Düngen",
                instructions: "Dosierung nach Herstellerangabe; in der Winterruhe bzw. bei starkem Wachstumsstopp pausieren.",
            },
            SpecialCareKind::LeafCleaning => CareText {
                title: "Blätter abwischen",
                instructions: "Blätter vorsichtig mit lauwarmem Wasser und weichem Tuch abwischen (auch die Unterseiten). Behaarte oder klebrige Blätter nicht abwischen.",
            },
            SpecialCareKind::Misting => CareText {
                title: "Besprühen",
                instructions: "Mit weichem Wasser fein besprühen und die Luftfeuchtigkeit erhöhen. Nicht in Blattrosetten, auf Blüten oder bei behaarten Blättern sprühen.",
            },
            SpecialCareKind::Rotating => CareText {
                title: "Drehen",
                instructions: "Den Topf um ein Viertel drehen, damit die Pflanze von allen Seiten gleichmäßig Licht bekommt.",
            },
            SpecialCareKind::Pruning => CareText {
                title: "Rückschnitt",
                instructions: "Verblühtes, trockene Blätter und zu lange Triebe mit sauberer Schere entfernen. Triebspitzen über einem Blattpaar kürzen.",
            },
            SpecialCareKind::PestControl => CareText {
                title: "Schädlingskontrolle",
                instructions: "Blattunterseiten, Triebspitzen und Stängel auf Schädlinge untersuchen. Bei Befall die Pflanze isolieren und gezielt behandeln.",
            },
            SpecialCareKind::Repotting => CareText {
                title: "Umtopfen",
                instructions: "In der Wachstumszeit (Frühjahr) in eine Nummer größer mit frischem, drainierendem Substrat umtopfen; danach einige Wochen nicht düngen. Nicht bei akutem Stress oder in der Winterruhe umtopfen.",
            },
            SpecialCareKind::Custom => CareText {
                title: "Eigene Aufgabe",
                instructions: "Eigene Pflegeaufgabe wie beschrieben erledigen.",
            },
        },
        Language::En => match kind {
            SpecialCareKind::Fertilize => CareText {
                title: "Fertilize",
                instructions: "Use the dose recommended by the manufacturer; skip during winter dormancy or when growth has stopped.",
            },
            SpecialCareKind::LeafCleaning => CareText {
                title: "Wipe leaves",
                instructions: "Gently wipe the leaves with lukewarm water and a soft cloth (including the undersides). Do not wipe hairy or sticky leaves.",
            },
            SpecialCareKind::Misting => CareText {
                title: "Misting",
                instructions: "Mist finely with soft water to raise humidity. Do not spray into leaf rosettes, onto flowers or hairy leaves.",
            },
            SpecialCareKind::Rotating => CareText {
                title: "Rotate",
                instructions: "Turn the pot a quarter turn so the plant gets even light from all sides.",
            },
            SpecialCareKind::Pruning => CareText {
                title: "Pruning",
                instructions: "Remove spent flowers, dry leaves and overlong shoots with clean scissors. Pinch shoot tips above a pair of leaves.",
            },
            SpecialCareKind::PestControl => CareText {
                title: "Pest check",
                instructions: "Check leaf undersides, shoot tips and stems for pests. If infested, isolate the plant and treat it specifically.",
            },
            SpecialCareKind::Repotting => CareText {
                title: "Repot",
                instructions: "Repot in spring (during active growth) into one size larger with fresh, draining substrate; do not fertilize for a few weeks afterwards. Avoid repotting when the plant is stressed or dormant.",
            },
            SpecialCareKind::Custom => CareText {
                title: "Custom task",
                instructions: "Complete the custom care task as described.",
            },
        },
        Language::Fr => match kind {
            SpecialCareKind::Fertilize => CareText {
                title: "Fertiliser",
                instructions: "Utiliser la dose indiquée par le fabricant ; arrêter pendant le repos hivernal ou quand la croissance est à l'arrêt.",
            },
            SpecialCareKind::LeafCleaning => CareText {
                title: "Essuyer les feuilles",
                instructions: "Essuyer délicatement les feuilles avec de l'eau tiède et un chiffon doux (y compris le dessous). Ne pas essuyer les feuilles poilues ou collantes.",
            },
            SpecialCareKind::Misting => CareText {
                title: "Brumiser",
                instructions: "Brumiser finement avec de l'eau douce pour augmenter l'humidité. Ne pas vaporiser dans les rosettes, sur les fleurs ou les feuilles poilues.",
            },
            SpecialCareKind::Rotating => CareText {
                title: "Faire pivoter",
                instructions: "Tourner le pot d'un quart de tour pour que la plante reçoive une lumière homogène de tous les côtés.",
            },
            SpecialCareKind::Pruning => CareText {
                title: "Taille",
                instructions: "Retirer les fleurs fanées, les feuilles sèches et les tiges trop longues avec des ciseaux propres. Pincer les extrémités au-dessus d'une paire de feuilles.",
            },
            SpecialCareKind::PestControl => CareText {
                title: "Contrôle des parasites",
                instructions: "Inspecter le dessous des feuilles, les extrémités et les tiges à la recherche de parasites. En cas d'infestation, isoler la plante et la traiter.",
            },
            SpecialCareKind::Repotting => CareText {
                title: "Rempotage",
                instructions: "Rempoter au printemps (pendant la croissance) dans un pot d'une taille supérieure avec un substrat frais et drainant ; ne pas fertiliser pendant quelques semaines ensuite. Éviter le rempotage en cas de stress ou de repos hivernal.",
            },
            SpecialCareKind::Custom => CareText {
                title: "Tâche personnalisée",
                instructions: "Effectuer la tâche d'entretien personnalisée comme décrit.",
            },
        },
        Language::Es => match kind {
            SpecialCareKind::Fertilize => CareText {
                title: "Fertilizar",
                instructions: "Usar la dosis indicada por el fabricante; suspender durante el reposo invernal o cuando el crecimiento se detenga.",
            },
            SpecialCareKind::LeafCleaning => CareText {
                title: "Limpiar las hojas",
                instructions: "Limpiar las hojas con cuidado con agua tibia y un paño suave (también el envés). No limpiar hojas peludas o pegajosas.",
            },
            SpecialCareKind::Misting => CareText {
                title: "Pulverizar",
                instructions: "Pulverizar finamente con agua blanda para aumentar la humedad. No rociar en rosetas, flores u hojas peludas.",
            },
            SpecialCareKind::Rotating => CareText {
                title: "Girar",
                instructions: "Girar la maceta un cuarto de vuelta para que la planta reciba luz uniforme por todos lados.",
            },
            SpecialCareKind::Pruning => CareText {
                title: "Poda",
                instructions: "Retirar flores marchitas, hojas secas y brotes demasiado largos con tijeras limpias. Pinzar las puntas por encima de un par de hojas.",
            },
            SpecialCareKind::PestControl => CareText {
                title: "Control de plagas",
                instructions: "Revisar el envés de las hojas, las puntas y los tallos en busca de plagas. Si hay infestación, aislar la planta y tratarla.",
            },
            SpecialCareKind::Repotting => CareText {
                title: "Trasplante",
                instructions: "Trasplantar en primavera (durante el crecimiento activo) a una maceta una talla mayor con sustrato fresco y drenante; no fertilizar durante unas semanas después. Evitar el trasplante si la planta está estresada o en reposo invernal.",
            },
            SpecialCareKind::Custom => CareText {
                title: "Tarea personalizada",
                instructions: "Realizar la tarea de cuidado personalizada según la descripción.",
            },
        },
        Language::Zh => match kind {
            SpecialCareKind::Fertilize => CareText {
                title: "施肥",
                instructions: "按说明书用量施肥；冬季休眠或生长明显停滞时暂停。",
            },
            SpecialCareKind::LeafCleaning => CareText {
                title: "擦拭叶片",
                instructions: "用温水和软布轻轻擦拭叶片（包括叶背）。有绒毛或黏性的叶片不要擦拭。",
            },
            SpecialCareKind::Misting => CareText {
                title: "喷水增湿",
                instructions: "用软水细雾喷洒以增加空气湿度。不要喷入叶心、花朵或带绒毛的叶片。",
            },
            SpecialCareKind::Rotating => CareText {
                title: "转动花盆",
                instructions: "将花盆转动四分之一圈，让植株各面均匀受光。",
            },
            SpecialCareKind::Pruning => CareText {
                title: "修剪",
                instructions: "用干净的剪刀剪除残花、枯叶和过长枝条。在叶对上方摘心。",
            },
            SpecialCareKind::PestControl => CareText {
                title: "病虫害检查",
                instructions: "检查叶片背面、嫩梢和茎干是否有害虫。发现虫害时隔离植株并针对性处理。",
            },
            SpecialCareKind::Repotting => CareText {
                title: "换盆",
                instructions: "在春季生长旺盛时换入大一号的花盆，使用新鲜、排水良好的基质；换盆后几周内不要施肥。植株受胁迫或冬季休眠时不要换盆。",
            },
            SpecialCareKind::Custom => CareText {
                title: "自定义任务",
                instructions: "按说明完成自定义养护任务。",
            },
        },
        Language::Tl => match kind {
            SpecialCareKind::Fertilize => CareText {
                title: "Magpataba",
                instructions: "Gamitin ang dosis na nakasaad sa produkto; itigil sa panahon ng taglamig o kapag tumigil ang paglaki.",
            },
            SpecialCareKind::LeafCleaning => CareText {
                title: "Punasan ang mga dahon",
                instructions: "Malumanay na punasan ang mga dahon gamit ang maligamgam na tubig at malambot na tela (pati ilalim). Huwag punasan ang mabalahibo o malagkit na dahon.",
            },
            SpecialCareKind::Misting => CareText {
                title: "Pag-spray ng tubig",
                instructions: "Banayad na i-spray ang malambot na tubig para taasan ang halumigmig. Huwag i-spray sa rosette, bulaklak o mabalahibong dahon.",
            },
            SpecialCareKind::Rotating => CareText {
                title: "Pag-ikot ng paso",
                instructions: "Iikot ang paso nang sangkapat na ikot para pantay ang liwanag sa lahat ng panig.",
            },
            SpecialCareKind::Pruning => CareText {
                title: "Pagpupungos",
                instructions: "Alisin ang mga lantang bulaklak, tuyong dahon at masyadong mahabang sanga gamit ang malinis na gunting. Kurutin ang dulo ng sanga sa itaas ng pares ng dahon.",
            },
            SpecialCareKind::PestControl => CareText {
                title: "Pagsusuri ng peste",
                instructions: "Suriin ang ilalim ng dahon, dulo ng sanga at tangkay para sa peste. Kapag may peste, ihiwalay ang halaman at gamutin ito.",
            },
            SpecialCareKind::Repotting => CareText {
                title: "Palitan ng paso",
                instructions: "Ilipat sa mas malaking paso tuwing tagsibol (habang lumalaki) gamit ang sariwa at maluwag na substrate; huwag magpataba ng ilang linggo pagkatapos. Iwasan ang paglilipat kapag stress ang halaman o tulog sa taglamig.",
            },
            SpecialCareKind::Custom => CareText {
                title: "Pasadyang gawain",
                instructions: "Gawin ang pasadyang gawain sa pag-aalaga ayon sa paglalarawan.",
            },
        },
        Language::UiOnly(_) => unreachable!("ui-only languages already map to English"),
    }
}

pub fn kind_title(kind: SpecialCareKind, language: Language) -> &'static str {
    text(kind, language).title
}

pub fn kind_instructions(kind: SpecialCareKind, language: Language) -> &'static str {
    text(kind, language).instructions
}
