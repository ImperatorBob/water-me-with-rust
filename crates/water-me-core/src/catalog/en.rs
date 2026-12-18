//! English presentation layer for the researched plant catalogue.
//!
//! This module contains **translations only** — no care values, intervals,
//! amounts, water quality or seasonal factors are defined here. German
//! (`CATALOG`) stays the canonical source of truth; `Language::En` merely
//! swaps the text fields. That keeps the data model, the SQLite schema and
//! the CLI untouched and makes a third language a single new table.
//!
//! For the growth-form-derived entries, `form` supplies shared English
//! `care_notes` / `health_signs` via `form_text()`. Species with their own
//! researched German prose also have their own English prose here.

use super::GrowthForm;

/// One English catalogue entry. `None` text falls back to the growth-form
/// defaults (or to German when no translation exists at all).
pub(super) struct EnEntry {
    pub(super) key: &'static str,
    pub(super) name: &'static str,
    pub(super) aliases: &'static [&'static str],
    pub(super) form: Option<GrowthForm>,
    pub(super) notes: Option<&'static str>,
    pub(super) signs: Option<&'static str>,
}

const fn en(
    key: &'static str,
    name: &'static str,
    aliases: &'static [&'static str],
    form: Option<GrowthForm>,
) -> EnEntry {
    EnEntry {
        key,
        name,
        aliases,
        form,
        notes: None,
        signs: None,
    }
}

impl EnEntry {
    const fn notes(mut self, notes: &'static str) -> Self {
        self.notes = Some(notes);
        self
    }
    const fn signs(mut self, signs: &'static str) -> Self {
        self.signs = Some(signs);
        self
    }
}

pub(super) fn find(key: &str) -> Option<&'static EnEntry> {
    EN_CATALOG.iter().find(|entry| entry.key == key)
}

/// Shared English care prose per growth form (notes, health signs).
pub(super) const fn form_text(form: GrowthForm) -> (&'static str, &'static str) {
    match form {
        GrowthForm::Foliage => (
            "Bright indirect light; keep evenly slightly moist, let the top 1-2 cm dry out, never waterlog. Water less and stop feeding in winter. Feed weakly every 4 weeks. Repotting: every 1-2 years in spring, one size up, loose potting mix.",
            "Yellow leaves with wet soil = overwatering; brown tips = dry air or salt build-up; drooping leaves = thirst; pale leaves = too little light.",
        ),
        GrowthForm::Aroid => (
            "High humidity, provide a moss pole or trellis, wipe leaves occasionally. Let the top 1-2 cm dry out, never waterlog; water less in winter. Feed weakly every 4 weeks. Repotting: every 2 years in spring, coarse free-draining mix, renew the pole.",
            "Yellow leaves = too wet; brown edges = dry air; small unfenestrated leaves = too little light; black soft stems = root rot.",
        ),
        GrowthForm::Succulent => (
            "Let the substrate dry out completely between waterings; in winter only every 4-6 weeks. Very bright, no waterlogging (rot), no water left in the rosette. Feed 2-3 times in the growing season with succulent fertiliser. Repotting: every 2-3 years in spring into cactus mix, shallow pot, only one size up; keep dry for a few days afterwards.",
            "Soft, translucent leaves = overwatering; shrivelled leaves = thirst; pale, stretched rosettes = too little light; brown tips = sunburn or salt build-up.",
        ),
        GrowthForm::Cactus => (
            "Water only when the substrate is completely dry; almost no water during winter dormancy. Full sun, mineral substrate. Feed 1-2 times in the growing season with cactus fertiliser. Repotting: every 3-4 years in spring, one size up, wear gloves; keep dry for a week afterwards.",
            "Soft or black spots = rot; shrivelled skin = thirst; yellow, elongated growth = too little light; no flowers = missing winter dormancy.",
        ),
        GrowthForm::Carnivorous => (
            "Distilled or rain water ONLY - tap water kills the plant. Stand the pot in 1-2 cm of water, never let it dry out. Nutrient-poor substrate (peat/coir + quartz sand), NEVER fertilise, do not trigger traps for fun. Very bright. Cool, drier winter dormancy. Repotting: every 2-3 years in early spring into fresh nutrient-poor substrate, no potting soil.",
            "Black, rotting leaves = too wet or wrong water; brown traps = natural ageing or dry air; no new traps = too little light or missing dormancy; pale rosette = minerals in the water.",
        ),
        GrowthForm::Herb => (
            "Water regularly, never let the top layer dry out completely, but avoid waterlogging. Sunny and warm, harvest shoot tips regularly to keep the plant bushy. Feed weakly every 2-3 weeks. Repotting: as needed in spring, one size up, loose herb compost; re-sow annual species every year.",
            "Wilted leaves with dry soil = thirst; yellow leaves = waterlogging or nutrient deficiency; leggy shoots = too little light; brown leaf tips = sunburn or salt.",
        ),
        GrowthForm::Vegetable => (
            "Keep evenly moist, slightly more during growth and fruiting, but no waterlogging. Full sun, warm, feed every 1-2 weeks. Repotting: move young plants into a sufficiently large pot/container, one size up, rich loose soil; water thoroughly afterwards.",
            "Yellow leaves = nutrient deficiency or too wet; wilting with wet soil = root rot; brown edges = drought or sunburn; no fruit = too little light or lack of pollination.",
        ),
        GrowthForm::Bulb => (
            "Water moderately, let the top layer dry out - bulbs cannot stand waterlogging. Stop watering once the foliage dies back (harvest/dormancy). Full sun, feed weakly every 2-3 weeks. Repotting: plant bulbs or offsets in autumn/spring into loose sandy soil, tips just above the surface.",
            "Soft, smelly bulb = rot from waterlogging; yellow limp leaves = too wet or nutrient deficiency; premature bolting = drought/heat stress; small bulbs = too little light or overcrowding.",
        ),
        GrowthForm::Citrus => (
            "Very bright to full sun, outdoors in summer, cool (5-10 C) and bright in winter; acclimatise slowly before moving (otherwise leaf drop). Keep evenly moist but not waterlogged - let the top 2 cm dry out. Soft/distilled water (salt sensitive). Feed with citrus fertiliser every 1-2 weeks from March to September, reduce sharply in winter. Repotting: every 3-4 years in spring, only one size up, citrus compost, do not bury the root collar.",
            "Yellow leaves with green veins = iron deficiency from hard water; leaf drop = cold, draughts or a change of location; sticky leaves = aphids or scale; no fruit = too little light.",
        ),
        GrowthForm::Fern => (
            "Keep evenly moist, never let it dry out completely; high humidity, mist regularly with soft water. Bright indirect light, no direct sun. Feed weakly every 4-6 weeks, not at all in winter. Repotting: every 1-2 years in spring, humus-rich loose soil; the clump can be divided at the same time.",
            "Brown, crispy pinnae = dry air or salt; grey limp fronds = completely dried out; yellow fronds = waterlogging; leaf drop = too dark or draughts.",
        ),
        GrowthForm::Palm => (
            "Keep evenly moist, let the surface dry before the next watering and flush through (washes out salts). Bright indirect light, soft water, shower the fronds occasionally against spider mites. Feed weakly every 2-4 weeks in summer. Repotting: every 2-3 years in spring, only one size up, free-draining palm compost, do not plant too deep - palms dislike root disturbance.",
            "Brown leaf tips = salts/fluoride, dry air or draughts; yellow fronds = too wet or nutrient deficiency; webbing and speckled leaves = spider mites; brown lower fronds = normal ageing.",
        ),
        GrowthForm::Orchid => (
            "In bark or sphagnum, NOT in potting soil. Flush thoroughly weekly with lukewarm soft water and let it drain well; no ice cubes, no softened water, never stand in water. Feed weakly every 2 weeks. Repotting: every 2-3 years after flowering into fresh bark once the substrate rots and stays too wet.",
            "Wrinkled, leathery leaves = thirst or (more often) root rot; yellow leaves = too much direct light; silvery-grey firm roots = healthy, brown-mushy = rotten; no flowers = too little light or missing night-time temperature drop.",
        ),
        GrowthForm::Flowering => (
            "Keep evenly moist but not waterlogged; bright indirect light, no direct midday sun. Feed weakly every 1-2 weeks while flowering, then reduce. Remove spent blooms regularly. Repotting: every 1-2 years after flowering/in spring, one size up, loose soil; do not feed for 2-3 weeks after repotting.",
            "Bud drop = dryness, change of location or draughts; yellow leaves = waterlogging; pale leaves and no flowers = too little light; brown leaf edges = dry air or fertiliser salts.",
        ),
        GrowthForm::Woody => (
            "Bright to full sun, protect from cold and draughts. Water moderately, let the top 2-3 cm dry out; much less in winter and no feeding. Feed every 2-4 weeks in summer. Repotting: every 2-3 years in spring, one size up, heavier soil for stability; avoid moving the plant (otherwise leaf drop).",
            "Sudden leaf drop = change of location, draughts or cold; yellow leaves = too wet; brown crispy edges = dry air or sunburn; bare long shoots = too little light.",
        ),
    }
}

/// English names, aliases and (where researched) species-specific prose for
/// all 201 catalogue keys. Order matches `CATALOG`.
pub(super) static EN_CATALOG: &[EnEntry] = &[
    // --- 1-25: individually researched species ---------------------------
    en("monstera", "Monstera", &["Swiss Cheese Plant", "Window Leaf"], None)
        .notes("Bright but no direct sun. Water only when the top 2-3 cm of soil are dry, then thoroughly; never leave it standing in water. Much less in winter. Wipe leaves regularly, feed at half strength every 2 weeks while growing. Repotting: every 2 years in spring, one size up, coarse free-draining mix, renew the moss pole.")
        .signs("Drooping or curled leaves = thirst; yellow lower leaves with wet soil = overwatering; brown tips = dry air or salt build-up; new leaves without splits = too little light."),
    en("sansevieria", "Snake Plant", &["Sansevieria", "Mother-in-Law's Tongue", "Dracaena trifasciata"], None)
        .notes("Water only when the substrate is completely dry; never leave water in the leaf rosette (rot). Tolerates dry air and low light. In winter only every 4-8 weeks. As a Dracaena it is fluoride sensitive: use distilled or rain water. Feed at half strength only in the growing season. Repotting: only every 3-4 years in spring, shallow pot with cactus mix; it likes being root-bound.")
        .signs("Soft, yellow or folded leaves = overwatering/root rot; wrinkled, curled leaves = thirst; brown tips = irregular watering, tap water or too much fertiliser."),
    en("ficus", "Rubber Plant", &["Ficus elastica", "Rubber Tree"], None)
        .notes("Keep evenly slightly moist but not wet: let the top 2-3 cm dry before the next watering. Bright indirect light, protect from cold and draughts. Wipe leaves with a damp cloth. In winter water every 2-3 weeks and do not feed. The sap irritates skin and is toxic to pets. Repotting: every 2 years in spring, one size up; do not feed for 4-6 weeks afterwards.")
        .signs("Yellow leaves with wet soil = too much water; leaf drop = too little light, cold or draughts; curled leaves = thirst; dull leaves = dust or lack of light."),
    en("pothos", "Pothos", &["Devil's Ivy", "Epipremnum aureum", "Golden Pothos"], None)
        .notes("Let the top 1-2 cm dry, then water thoroughly; tolerates the occasional missed watering. Bright to semi-shade, no direct midday sun. Water less in winter. Feed weakly every 4-8 weeks. Toxic to pets. Repotting: every 2 years in spring, one size up; cuttings root easily in water.")
        .signs("Yellow leaves with moist soil = overwatering; crispy brown leaves = too dry or too much sun; pale small leaves = nutrient deficiency; black soft stems = root rot."),
    en("spider-plant", "Spider Plant", &["Chlorophytum", "Airplane Plant"], None)
        .notes("Use only distilled or rain water: fluoride/chlorine in tap water causes brown leaf tips. Keep evenly slightly moist, slightly drier in winter. Produces plantlets on runners. Feed only weakly - too much fertiliser also browns the tips. Repotting: about annually in spring (the fleshy roots otherwise split the pot); detach plantlets then.")
        .signs("Brown tips = tap water, dry heating air or too much fertiliser; pale/limp leaves = thirst; yellow mushy leaves = waterlogging; brown streaks in winter = too much water during dormancy."),
    en("cactus", "Cactus", &["Cactaceae"], None)
        .notes("Water only when the substrate is completely dry, then soak and let it dry out fully. Full sun. Winter dormancy October-February: almost no water and no fertiliser. Feed 1-2 times in the growing season with cactus fertiliser. Repotting: every 3-4 years in spring in cactus substrate, only one size up; keep dry for a week afterwards.")
        .signs("Soft, translucent or black spots = rot from too much water; shrunken, sunken skin = thirst; pale elongated growth = too little light."),
    en("peace-lily", "Peace Lily", &["Spathiphyllum"], None)
        .notes("Use filtered or distilled water - fluoride/chlorine causes brown leaf tips. Keep evenly moist, high humidity, no direct sun. The white 'flowers' are bracts. Feed weakly every 6 weeks, not at all in winter. Repotting: every 1-2 years in spring, one size up; water thoroughly afterwards.")
        .signs("Dramatically drooping leaves = acute thirst (recovers quickly after watering); brown tips = tap water or too much fertiliser; yellow leaves = waterlogging; no flowers = too little light."),
    en("aloe", "Aloe Vera", &["Aloe", "Aloe barbadensis"], None)
        .notes("Let the substrate dry out completely between waterings, then water thoroughly. Very bright to sunny, not below 10 C. Winter dormancy: almost no water, no feeding. At most 1-2 times a year in spring/summer with succulent fertiliser. Repotting: every 2-3 years in spring in succulent mix, shallow pot; offsets can be separated.")
        .signs("Mushy, translucent leaves = overwatering; thin, sunken leaves = thirst; reddish-brown discolouration = too much sun or drought stress; brown tips = irregular watering."),
    en("calathea", "Calathea", &["Prayer Plant", "Calathea orbifolia"], None)
        .notes("Only distilled or rain water (fluoride/salts -> brown leaf tips). Evenly moist but no waterlogging; humidity above 60 %, no direct sun. Leaves curl up in the evening and unfold in the morning - this is normal. Feed weakly every 4 weeks. Repotting: every 1-2 years in spring, loose humus-rich soil, do not choose too large a pot.")
        .signs("Brown crispy leaf edges = dry air or tap water; leaves curled during the day = thirst/heat; yellow leaves = waterlogging; no leaf movement = too little light or stress."),
    en("maranta", "Prayer Plant", &["Maranta", "Herringbone Plant"], None)
        .notes("Like Calathea: distilled water, evenly moist, high humidity. The leaves fold together in the evening ('prayer') and open in the morning. Bright indirect light, no direct sun. Feed weakly. Repotting: every 1-2 years in spring, rather shallow pot with loose soil.")
        .signs("Brown tips = dry air or salts in the water; pale bleached leaves = too much sun; limp leaves = thirst or waterlogging; no leaf movement = too dark."),
    en("fiddle-leaf-fig", "Fiddle Leaf Fig", &["Ficus lyrata"], None)
        .notes("Let the top 2-5 cm dry, then water until it runs out of the bottom; empty the saucer. Very bright but no direct midday sun. Dislikes being moved and draughts. Feed every 2 weeks in summer. Repotting: every 1-2 years in spring, one size up, heavy soil for stability.")
        .signs("Brown spots and leaf drop with wet soil = overwatering; crispy brown edges = too dry; yellow leaves = nutrient deficiency or draughts; sudden leaf drop = change of location."),
    en("dragon-tree", "Dragon Tree", &["Dracaena marginata", "Madagascar Dragon Tree"], None)
        .notes("Fluoride sensitive (like all Dracaena): use distilled or rain water, otherwise leaf tips discolour. Let the top ~5 cm of substrate dry, then water thoroughly; much less in winter. Bright indirect light. Feed weakly. Repotting: every 2-3 years in spring, free-draining soil with a little perlite.")
        .signs("Brown or yellow leaf tips = fluoride/salts in tap water or dry air; yellow lower leaves = normal or too wet; soft trunk = root rot from waterlogging."),
    en("zz-plant", "ZZ Plant", &["Zamioculcas", "Zanzibar Gem"], None)
        .notes("Water only when the substrate is completely dry (every 2-4 weeks in summer, 4-6 weeks in winter). The rhizomes store water - overwatering is the biggest risk. Tolerates low light. Feed rarely and weakly. The sap irritates skin and is toxic to pets. Repotting: every 3-4 years in spring, only one size up, very free-draining soil.")
        .signs("Yellow soft leaves = overwatering/root rot; wrinkled leaflets = thirst; no new growth = too little light; brown spots = cold or sunburn."),
    en("pilea", "Chinese Money Plant", &["Pilea", "Pancake Plant", "Missionary Plant"], None)
        .notes("Water when the soil is dry (weekly in summer, every 2 weeks in winter). Bright indirect light, rotate the pot occasionally so the stem grows straight. Produces offshoots ('pups') that can be separated. Feed sparingly. Repotting: every 1-2 years in spring, one size up, free-draining soil.")
        .signs("Drooping soft leaves = overwatering; pale leggy stems = too little light; brown spots = direct midday sun; small leaves = nutrient deficiency."),
    en("jade-plant", "Jade Plant", &["Crassula ovata", "Money Tree"], None)
        .notes("Let the substrate dry out completely between waterings; in winter only about monthly. Full sun and rather cool in winter. Feed 2-3 times in the growing season with succulent fertiliser. Repotting: every 2-3 years in spring in cactus mix, a heavy pot for stability; do not water for a few days afterwards.")
        .signs("Soft, glassy or translucent leaves = overwatering; shrivelled wrinkled leaves = thirst; leaf drop = cold, draughts or a sudden change of location."),
    en("crassula-swaziensis", "Velvet Money Tree", &["Crassula swaziensis", "Money Stonecrop", "Swati Crassula", "Swazieplakkie"], None)
        .notes("Let the substrate dry out completely between waterings; water moderately from spring to autumn and only sparingly in winter. Avoid wetting the leaves - too much water and poor drainage cause root rot and rust-like spots on the leaves. Bright to full sun; tolerates heat and moderate frost. Feed monthly with a balanced liquid fertiliser during the growing season, not in winter. Propagate from softwood stem or leaf cuttings in spring or summer. Repotting: every 2-3 years in spring into free-draining cactus compost, shallow pot; do not water for a few days afterwards.")
        .signs("Soft, glassy or mushy leaves = overwatering/root rot; rust-like spots = waterlogging; wrinkled thin leaves = thirst; reddish-purple leaves = heat or drought stress (usually harmless); sticky leaves or white fluff = aphids or mealybugs."),
    en("holiday-cactus", "Christmas Cactus", &["Schlumbergera", "Thanksgiving Cactus"], None)
        .notes("Keep evenly moist during bud and flower formation - dryness makes the buds drop; water less after flowering. For flower formation, about 6 weeks of cooler temperatures and short days from autumn (no artificial light in the evening). Feed weakly every 2 weeks in summer. Repotting: only every 3 years in spring, one size up, loose epiphyte mix (not heavy potting soil).")
        .signs("Bud drop = dryness, change of location or draughts; soft glassy segments = waterlogging; reddish segments = too much direct sun or nutrient deficiency; no flowers = not enough dark hours."),
    en("orchid", "Orchid", &["Phalaenopsis", "Moth Orchid"], None)
        .notes("In bark or sphagnum, NOT in normal potting soil. Flush thoroughly with lukewarm water about weekly and let it drain well; never stand in water, but never dry out completely either. No ice cubes, no softened/salty water. Feed weakly every 2 weeks. After flowering cut the spike above the third node. Repotting: every 2-3 years after flowering into fresh bark once the old substrate rots and stays too wet.")
        .signs("Wrinkled leathery leaves = thirst or (more often) root rot from waterlogging; yellow leaves = too much direct light; silvery-grey firm roots = healthy, brown-mushy = rotten; no flowers = too little light or missing night-time temperature drop."),
    en("boston-fern", "Boston Fern", &["Nephrolepis", "Sword Fern"], None)
        .notes("Keep evenly moist, never dry out completely; high humidity, mist regularly with soft water. Low-salt/distilled water - salts cause brown tips. Bright indirect light, no direct sun. Feed weakly every 4-6 weeks in summer, not at all in winter. Repotting: every 1-2 years in spring, humus-rich loose soil; the clump can be divided.")
        .signs("Brown crispy pinnae = dry air or salt build-up; grey limp fronds = completely dried out; yellow fronds = waterlogging; leaf drop = too dark or draughts."),
    en("weeping-fig", "Weeping Fig", &["Ficus benjamina"], None)
        .notes("Let the top 2-5 cm dry, then water thoroughly; only moderately moist in winter. Very bright but no direct midday sun. Very sensitive to being moved, draughts and cold - avoid relocating it. Wipe leaves occasionally with lukewarm water. Repotting: every 2-3 years in spring and only when heavily root-bound, one size up.")
        .signs("Sudden massive leaf drop = change of location, draughts, cold or irregular watering; yellow leaves = too wet; sticky leaves/webbing = aphids or spider mites in dry heating air."),
    en("hoya", "Hoya", &["Wax Plant", "Porcelain Flower"], None)
        .notes("Water only when the substrate is almost dry - it tolerates drought better than wetness. Bright with some morning/evening sun; flowers best when slightly root-bound. Do NOT remove the flower spur after flowering, it blooms there again. Feed weakly in summer. Repotting: only every 2-3 years in spring, one size up, very loose soil; do not feed for 5-6 weeks afterwards.")
        .signs("Wrinkled slightly soft leaves = thirst; yellow dropping leaves = waterlogging/root rot; no flowers = too little light; sticky leaves = mealybugs or aphids."),
    en("african-violet", "African Violet", &["Saintpaulia"], None)
        .notes("Water from BELOW (saucer or wick): water on the hairy leaves causes spots, water in the rosette causes crown rot. Lukewarm soft water; evenly moist but never wet. Bright indirect light, no direct sun (otherwise pale patches). Feed very weakly but regularly. Repotting: every 6-12 months into fresh loose soil, keep the crown above the soil, keep the pot rather small.")
        .signs("Yellow mushy leaves = overwatering or crown rot; brown spots on leaves = cold water or sun on wet leaves; pale leaves and no flowers = too little light; white crust on the pot rim = too much fertiliser."),
    en("cast-iron-plant", "Cast Iron Plant", &["Aspidistra"], None)
        .notes("Very tough: tolerates low light, dry heating air and the occasional missed watering. Water when the top 2-3 cm are dry; sparingly in winter. No direct sun. Feed rarely and weakly. Repotting: only every 4-5 years in spring, one size up - it strongly dislikes root disturbance; divide the clump then.")
        .signs("Brown leaf tips = dry air, salts or too much sun; yellow leaves = waterlogging; pale bleached leaves = too bright; curled leaves = prolonged drought."),
    en("tradescantia", "Tradescantia", &["Wandering Jew", "Inch Plant", "Zebrina", "Zebrakraut", "Zebrakraut Discolor"], None)
        .notes("Water moderately but regularly (the top centimetre may dry), never let it dry out completely. Bright indirect light - only in good light do the stripes stay strong. Pinch back shoots regularly or it becomes leggy; cuttings root very easily in water. Feed weakly every 4-6 weeks. Repotting: every 1-3 years in spring, one size up; raise bare older plants anew from cuttings.")
        .signs("Long bare shoots with pale leaves = too little light (leggy); crispy leaf tips = too dry; brown mushy leaves = waterlogging; loss of stripes = too dark."),
    en("syngonium", "Arrowhead Plant", &["Syngonium", "Goosefoot Plant"], None)
        .notes("Let the top 1-2 cm dry, keep evenly slightly moist, high humidity. Young leaves are arrow-shaped, adult ones lobed - both are normal. Pinch shoots for bushy growth. The sap contains calcium oxalate and is toxic to pets and children. Feed weakly every 4-8 weeks. Repotting: every 1-2 years in spring, one size up, loose soil; water a little less for a week afterwards.")
        .signs("Yellow lower leaves = overwatering; brown crispy leaf edges = dry air or cold; pale small leaves = too little light; drooping leaves = thirst or root rot."),
    en("parlor-palm", "Parlor Palm", &["Chamaedorea", "Neanthe Bella Palm"], None)
        .notes("Evenly moist but no waterlogging: let the surface dry before the next watering and flush through (washes out salts). Soft water, shower the fronds occasionally to prevent spider mites. Tolerates lower light; non-toxic to pets. Feed sparingly. Repotting: every 2-3 years in spring, only one size up, loose free-draining soil, do not plant too deep (overpotting causes root rot).")
        .signs("Brown leaf tips = salts/fluoride in the water, dry air or draughts; yellow fronds = too wet or nutrient deficiency; fine webbing and speckled leaves = spider mites; brown lower fronds = normal ageing."),

    // --- 26-35 Succulents -------------------------------------------------
    en("echeveria", "Echeveria", &["Mexican Snowball", "Hen and Chicks"], Some(GrowthForm::Succulent))
        .notes("Rosette succulent: never leave water standing in the rosette (rot), water from below only. Very bright, cool and dry in winter. Offsets ('chicks') can be separated. Repotting: every 2 years in spring into mineral cactus mix, shallow pot."),
    en("haworthia", "Haworthia", &["Zebra Haworthia"], Some(GrowthForm::Succulent)),
    en("lithops", "Living Stones", &["Lithops", "Pebble Plants"], Some(GrowthForm::Succulent))
        .notes("Living stones: water extremely sparingly. Do not water at all during the leaf-change phase in spring and after flowering, until the old leaves are dry. Very bright, mineral substrate, deep pot for the taproot. Repotting: every 3-4 years after flowering, only one size up."),
    en("kalanchoe", "Kalanchoe", &["Flaming Katy"], Some(GrowthForm::Succulent)),
    en("sedum", "Burro's Tail", &["Sedum", "Donkey Tail", "Stonecrop"], Some(GrowthForm::Succulent)),
    en("sempervivum", "Houseleek", &["Sempervivum", "Hens and Chicks"], Some(GrowthForm::Succulent)),
    en("gasteria", "Gasteria", &["Ox Tongue"], Some(GrowthForm::Succulent)),
    en("portulacaria", "Elephant Bush", &["Portulacaria afra", "Dwarf Jade"], Some(GrowthForm::Succulent)),
    en("sternwurz", "Chinese Dunce Cap", &["Orostachys", "Starwort"], Some(GrowthForm::Succulent))
        .notes("Starwort = Orostachys (Crassulaceae), a succulent rosette plant from East Asia. Very bright, overwinter cool and dry; water moderately in summer. Monocarpic: the rosette flowers once, then dies, but produces plenty of offsets. Repotting: every 2-3 years in spring into mineral substrate; detach and root offsets. Note: historically 'Sternwurz' also means Aster amellus, which is in the catalogue too."),
    en("graptopetalum", "Ghost Plant", &["Graptopetalum", "Mother of Pearl"], Some(GrowthForm::Succulent)),

    // --- 36-40 Carnivorous plants ------------------------------------------
    en("venus-flytrap", "Venus Flytrap", &["Dionaea"], Some(GrowthForm::Carnivorous))
        .notes("Distilled/rain/reverse-osmosis water ONLY - tap water kills it (NC State, RHS, Iowa State). Stand the pot in 1-2 cm of water in summer, never let it dry out. Nutrient-poor substrate, NEVER fertilise, do not feed or trigger traps for fun. Full sun. Winter dormancy: 3-4 months cool (5-10 C), less water, naturally shorter days. Repotting: every 2-3 years in early spring into fresh peat/coir-quartz sand mix, no potting soil.")
        .signs("Black traps = natural ageing, dry air or minerals in the water; no new traps = missing dormancy or too little light; pale rosette = tap water/hardness; soft black patches = waterlogging; no trap movement = dormancy or a weakened plant."),
    en("nepenthes", "Pitcher Plant", &["Nepenthes", "Tropical Pitcher Plant"], Some(GrowthForm::Carnivorous)),
    en("drosera", "Sundew", &["Drosera"], Some(GrowthForm::Carnivorous)),
    en("sarracenia", "Trumpet Pitcher", &["Sarracenia", "North American Pitcher Plant"], Some(GrowthForm::Carnivorous)),
    en("pinguicula", "Butterwort", &["Pinguicula"], Some(GrowthForm::Carnivorous)),

    // --- 41-48 Citrus ------------------------------------------------------
    en("calamondin", "Calamondin", &["Calamondin Orange", "Citrus mitis"], Some(GrowthForm::Citrus))
        .notes("Calamondin (Texas A&M, RHS): very bright, outdoors in summer, overwinter cool (5-10 C) and bright; acclimatise slowly for a week before moving (otherwise leaf drop). Let the top 2 cm dry, then water thoroughly, no waterlogging - standing wet kills citrus. Soft water (salt sensitive). Citrus fertiliser every 1-2 weeks March-September, half dose or pause in winter. Small sour fruit, entirely edible. Repotting: every 3-4 years in spring, only one size up, citrus compost, do not bury the root collar."),
    en("zitrone", "Lemon", &["Lemon Tree", "Citrus limon"], Some(GrowthForm::Citrus)),
    en("limette", "Lime", &["Key Lime", "Citrus aurantiifolia"], Some(GrowthForm::Citrus)),
    en("orange", "Orange", &["Sweet Orange", "Citrus sinensis"], Some(GrowthForm::Citrus)),
    en("mandarine", "Mandarin", &["Clementine", "Satsuma", "Citrus reticulata"], Some(GrowthForm::Citrus)),
    en("kumquat", "Kumquat", &["Fortunella"], Some(GrowthForm::Citrus)),
    en("grapefruit", "Grapefruit", &["Citrus paradisi"], Some(GrowthForm::Citrus)),
    en("pomeranze", "Bitter Orange", &["Seville Orange", "Citrus aurantium"], Some(GrowthForm::Citrus)),

    // --- 49-60 Herbs -------------------------------------------------------
    en("basilikum", "Basil", &["Sweet Basil", "Ocimum basilicum"], Some(GrowthForm::Herb))
        .notes("Basil: warm (>15 C), sunny, sheltered, evenly moist but no waterlogging - never water from above onto the leaves (fungal disease). Regularly cut shoot tips above a leaf pair, otherwise it bolts and turns bitter. Feed weakly every 2 weeks. Annual. Repotting: after buying, move into a larger pot with loose herb compost, one size up; re-sow several times a year."),
    en("minze", "Mint", &["Peppermint", "Mentha"], Some(GrowthForm::Herb))
        .notes("Mint is very thirsty and cannot tolerate drought; evenly moist but no waterlogging. It spreads via underground runners - always keep it in its own pot, or use a root barrier in the garden. Bright to partial shade. Feed weakly every 2-3 weeks, harvest regularly. Repotting: divide annually in spring, one size up, rich loose soil; it dies back in winter and re-sprouts."),
    en("petersilie", "Parsley", &["Petroselinum"], Some(GrowthForm::Herb)),
    en("schnittlauch", "Chives", &["Allium schoenoprasum"], Some(GrowthForm::Herb)),
    en("dill", "Dill", &["Anethum"], Some(GrowthForm::Herb)),
    en("koriander", "Coriander", &["Cilantro"], Some(GrowthForm::Herb)),
    en("thymian", "Thyme", &["Thymus", "Garden Thyme"], Some(GrowthForm::Herb)),
    en("rosmarin", "Rosemary", &["Salvia rosmarinus"], Some(GrowthForm::Herb)),
    en("salbei", "Sage", &["Garden Sage", "Salvia officinalis"], Some(GrowthForm::Herb)),
    en("oregano", "Oregano", &["Wild Marjoram"], Some(GrowthForm::Herb)),
    en("zitronenmelisse", "Lemon Balm", &["Melissa"], Some(GrowthForm::Herb)),
    en("majoran", "Marjoram", &["Sweet Marjoram"], Some(GrowthForm::Herb)),

    // --- 61-72 Vegetables, onions, bulbs ----------------------------------
    en("speisezwiebel", "Onion", &["Bulb Onion", "Allium cepa"], Some(GrowthForm::Bulb))
        .notes("Bulb onion: sunny, loose sandy soil, water moderately - waterlogging rots the bulb. As soon as the leaves yellow and flop over, stop watering completely, harvest and store dry/cool (curing). Feed weakly every 2-3 weeks, not towards the end. Repotting: plant sets/seed directly into the final pot in spring, set shallow (tip just above the soil), one size up; no deep containers."),
    en("knoblauch", "Garlic", &["Allium sativum"], Some(GrowthForm::Bulb)),
    en("lauch", "Leek", &["Allium porrum"], Some(GrowthForm::Bulb)),
    en("schalotte", "Shallot", &["Allium cepa aggregatum"], Some(GrowthForm::Bulb)),
    en("fruehlingszwiebel", "Spring Onion", &["Scallion", "Green Onion"], Some(GrowthForm::Bulb)),
    en("tomate", "Tomato", &["Solanum lycopersicum"], Some(GrowthForm::Vegetable)),
    en("paprika", "Pepper", &["Bell Pepper", "Chilli", "Capsicum"], Some(GrowthForm::Vegetable)),
    en("gurke", "Cucumber", &["Cucumis sativus"], Some(GrowthForm::Vegetable)),
    en("zucchini", "Zucchini", &["Courgette"], Some(GrowthForm::Vegetable)),
    en("karotte", "Carrot", &["Daucus carota"], Some(GrowthForm::Vegetable)),
    en("radieschen", "Radish", &["Raphanus"], Some(GrowthForm::Vegetable)),
    en("salat", "Lettuce", &["Lactuca sativa"], Some(GrowthForm::Vegetable)),

    // --- 73-80 Begonias and flowering plants -------------------------------
    en("begonia", "Begonia", &["Rex Begonia", "Painted Leaf Begonia"], Some(GrowthForm::Flowering))
        .notes("Begonias: bright indirect light, evenly slightly moist, but sensitive to waterlogging and cold water on the leaves (spots, mildew). Do not plant rhizome/leaf begonias too deep, preferably water from below. Water less in winter and do not feed. Feed weakly every 2 weeks. Repotting: every 1-2 years in spring into loose humus-rich soil, rather shallow pot; set rhizomes horizontally on the soil."),
    en("knollenbegonie", "Tuberous Begonia", &["Begonia tuberhybrida"], Some(GrowthForm::Flowering)),
    en("alpenveilchen", "Cyclamen", &["Persian Violet"], Some(GrowthForm::Flowering)),
    en("streptocarpus", "Cape Primrose", &["Streptocarpus"], Some(GrowthForm::Flowering)),
    en("primel", "Primrose", &["Primula"], Some(GrowthForm::Flowering)),
    en("weihnachtsstern", "Poinsettia", &["Euphorbia pulcherrima", "Christmas Star"], Some(GrowthForm::Flowering))
        .notes("Poinsettia: bright indirect light, water moderately, no waterlogging, not below 15 C and no draughts. For the red colour, about 6 weeks of 12-14 hours of uninterrupted darkness per day from September (short days). The milky sap irritates skin and mucous membranes. Repotting: every 1-2 years after flowering in spring, one size up, loose soil; do not feed for 2-3 weeks afterwards."),
    en("amaryllis", "Amaryllis", &["Hippeastrum", "Knight's Star"], Some(GrowthForm::Flowering)),
    en("bergaster", "European Michaelmas Daisy", &["Aster amellus", "Starwort"], Some(GrowthForm::Flowering))
        .notes("Historically 'Sternwurz' (DWDS) also means Aster amellus - a hardy perennial garden plant with small blue star-like flowers in late summer. Sunny, calcareous well-drained soil, water moderately, cut back in spring. Repotting: divide every 2-3 years in spring, one size up; rejuvenate the clump every 3-4 years or it flowers less."),

    // --- 81-85 Ferns -------------------------------------------------------
    en("frauenhaarfarn", "Maidenhair Fern", &["Adiantum"], Some(GrowthForm::Fern)),
    en("saumfarn", "Brake Fern", &["Pteris", "Cretan Brake"], Some(GrowthForm::Fern)),
    en("geweihfarn", "Staghorn Fern", &["Platycerium"], Some(GrowthForm::Fern)),
    en("nestfarn", "Bird's Nest Fern", &["Asplenium nidus"], Some(GrowthForm::Fern)),
    en("davallia", "Rabbit's Foot Fern", &["Davallia"], Some(GrowthForm::Fern)),

    // --- 86-95 Aroids and foliage plants ------------------------------------
    en("philodendron", "Philodendron", &["Heartleaf Philodendron"], Some(GrowthForm::Aroid)),
    en("dieffenbachie", "Dieffenbachia", &["Dumb Cane"], Some(GrowthForm::Aroid))
        .notes("Dieffenbachia: bright indirect light, evenly slightly moist, water less in winter. Feed weakly every 4 weeks. Wipe leaves occasionally. The sap contains calcium oxalate and is strongly irritating/toxic - wear gloves when cutting, keep away from children and pets. Repotting: every 2 years in spring, one size up, loose soil; water sparingly for a week afterwards."),
    en("alocasia", "Alocasia", &["Elephant Ear"], Some(GrowthForm::Aroid)),
    en("aglaonema", "Aglaonema", &["Chinese Evergreen"], Some(GrowthForm::Foliage)),
    en("anthurium", "Anthurium", &["Flamingo Flower"], Some(GrowthForm::Aroid)),
    en("caladium", "Caladium", &["Angel Wings"], Some(GrowthForm::Foliage)),
    en("fittonia", "Fittonia", &["Nerve Plant", "Mosaic Plant"], Some(GrowthForm::Foliage)),
    en("peperomia", "Peperomia", &["Baby Rubber Plant"], Some(GrowthForm::Foliage)),
    en("strelitzia", "Bird of Paradise", &["Strelitzia", "White Bird of Paradise"], Some(GrowthForm::Foliage)),
    en("kroton", "Croton", &["Codiaeum", "Joseph's Coat"], Some(GrowthForm::Woody)),

    // --- 96-100 Woody plants ----------------------------------------------
    en("yucca", "Yucca", &["Spineless Yucca", "Yucca elephantipes"], Some(GrowthForm::Woody)),
    en("cordyline", "Cordyline", &["Ti Plant", "Hawaiian Good Luck Plant"], Some(GrowthForm::Woody)),
    en("schefflera", "Schefflera", &["Umbrella Tree"], Some(GrowthForm::Woody)),
    en("zimmertanne", "Norfolk Island Pine", &["Araucaria heterophylla"], Some(GrowthForm::Woody)),
    en("hibiskus", "Hibiscus", &["Chinese Hibiscus", "Rose of China"], Some(GrowthForm::Woody)),

    // --- 102-201: 100 weitere Arten ---
    en("monstera-adansonii", "Swiss Cheese Vine", &["Monstera adansonii", "Swiss Cheese Vine"], Some(GrowthForm::Aroid))
        .notes("Bright indirect light, no direct midday sun. Let the top 2 cm of soil dry, then water thoroughly; avoid waterlogging. High humidity and a trellis or moss pole give support; wipe leaves regularly. Water less in winter. Feed weakly every 2-3 weeks. The sap with calcium oxalate is toxic to pets and children. Repotting: every 1-2 years in spring, one size up, loose free-draining soil.").signs("Yellow leaves with wet soil = overwatering; brown leaf edges = dry air; small leaves without holes = too little light; black soft stems = root rot."),
    en("philodendron-birkin", "Philodendron 'Birkin'", &["Philodendron Birkin"], Some(GrowthForm::Aroid))
        .notes("Bright indirect to bright light; the creamy stripes need good light but no direct midday sun. Let the top 2-3 cm dry, then water thoroughly; no waterlogging. Wipe leaves, high humidity. Water less in winter and do not feed. Feed weakly every 3-4 weeks. The sap is toxic to pets and children. Repotting: every 1-2 years in spring, one size up, loose soil.").signs("Yellow leaves = too wet; brown edges = dry air; plain green leaves = too little light; black soft stems = root rot."),
    en("philodendron-gloriosum", "Velvet Philodendron", &["Philodendron gloriosum"], Some(GrowthForm::Aroid))
        .notes("Bright indirect light, no direct midday sun. This creeping species grows along the ground: wide shallow pot, do not bury the rhizome. Let the top 2 cm dry, then water thoroughly, high humidity, no waterlogging. Water less in winter. Feed weakly every 3-4 weeks. The sap is toxic to pets/children. Repotting: every 1-2 years in spring, one size up, loose soil with bark and perlite.")
        .signs("Yellow leaves with wet soil = overwatering; brown edges = dry air; small leaves = too little light; black soft stems = root rot."),
    en("philodendron-micans", "Velvet Philodendron", &["Philodendron micans", "Philodendron hederaceum var. micans"], Some(GrowthForm::Aroid))
        .notes("Bright indirect light, protect from direct midday sun. Velvety heart-shaped leaves, climbing or trailing; let the top 2-3 cm dry, then water thoroughly, no waterlogging. High humidity, do not wipe leaves wet. Much less in winter. Feed weakly every 4 weeks. The sap is toxic to pets/children. Repotting: every 1-2 years in spring, one size up, loose free-draining soil with a moss pole.")
        .signs("Yellow leaves = too wet; brown edges = dry air; pale leaves = too much sun; black soft stems = root rot."),
    en("alocasia-zebrina", "Zebra Alocasia", &["Alocasia zebrina"], Some(GrowthForm::Aroid))
        .notes("Bright indirect light, high humidity; let the top 2 cm dry, keep evenly slightly moist, no waterlogging. Water less in winter when cooler (dormancy). Use soft water. Feed weakly every 2-3 weeks. The sap is toxic to pets/children. Repotting: every 1-2 years in spring, one size up, coarse free-draining mix.").signs("Yellow leaves = waterlogging; brown edges = dry air; wilting leaves = thirst or root rot; leaf drop in winter = normal dormancy."),
    en("alocasia-black-velvet", "Black Velvet Alocasia", &["Alocasia reginula 'Black Velvet'"], Some(GrowthForm::Aroid))
        .notes("Bright indirect light, no direct sun. Compact jewel alocasia: airy free-draining mix (bark, perlite, coir), let the top 2-3 cm dry, then water thoroughly; no waterlogging. High humidity, soft water. Cooler and much drier in winter (dormancy). Feed weakly every 3-4 weeks. The sap is toxic. Repotting: every 1-2 years in spring, only one size up, very airy mix.")
        .signs("Yellow leaves = waterlogging; brown edges = dry air; wilting leaves = thirst or root rot; leaf drop in winter = normal dormancy."),
    en("anthurium-clarinervium", "Velvet Anthurium", &["Anthurium clarinervium"], Some(GrowthForm::Aroid))
        .notes("Bright indirect light, no direct sun. Epiphytic velvet anthurium: very airy mix with bark, perlite and a little peat; let the top 2-3 cm dry, then water thoroughly; no waterlogging. High humidity above 60 %, soft water. Water less in winter. Feed weakly every 4-6 weeks. The sap is toxic. Repotting: every 1-2 years in spring, only one size up, airy orchid/aroid mix.")
        .signs("Yellow leaves = too wet; brown edges = dry air; wilting leaves = thirst or root rot; new leaves without pattern = too little light."),
    en("anthurium-crystallinum", "Crystal Anthurium", &["Anthurium crystallinum"], Some(GrowthForm::Aroid)),
    en("epipremnum-pinnatum", "Dragon Tail Plant", &["Epipremnum pinnatum"], Some(GrowthForm::Aroid))
        .notes("Bright indirect light, climbing plant with a moss pole; good light encourages larger, pinnate leaves. Let the top 2 cm dry, then water thoroughly, no waterlogging. Normal to high humidity, wipe leaves. Water less in winter. Feed weakly every 4 weeks. The sap is toxic to pets/children. Repotting: every 1-2 years in spring, one size up, loose free-draining soil.")
        .signs("Yellow leaves = too wet; small undivided leaves = too little light; brown edges = dry air; black soft stems = root rot."),
    en("scindapsus-pictus", "Satin Pothos", &["Silver Pothos", "Scindapsus pictus"], Some(GrowthForm::Aroid))
        .notes("Bright indirect to semi-shade, no direct midday sun. Climbing or trailing plant with silvery spots; let the top 2-3 cm dry, then water thoroughly, no waterlogging. Tolerates normal humidity. Water much less in winter. Feed weakly every 4-6 weeks. The sap is toxic to pets/children. Repotting: every 1-2 years in spring, one size up, loose free-draining soil; provide a support.")
        .signs("Yellow leaves with wet soil = overwatering; curled leaves = thirst; pale leaves = too little light; black soft stems = root rot."),
    en("rhaphidophora-tetrasperma", "Mini Monstera", &["Monstera minima", "Rhaphidophora tetrasperma"], Some(GrowthForm::Aroid))
        .notes("Bright indirect light; good light encourages the characteristic splits. Fast climber: provide a moss pole, let the top 2 cm dry, then water thoroughly, no waterlogging. High humidity, wipe leaves. Water less in winter. Feed weakly every 2-3 weeks. The sap is toxic to pets/children. Repotting: every 1-2 years in spring, one size up, loose free-draining soil.")
        .signs("Yellow leaves = too wet; undivided leaves = too little light; brown edges = dry air; black soft stems = root rot."),
    en("zantedeschia-aethiopica", "Calla Lily", &["Calla Lily", "Zantedeschia aethiopica"], Some(GrowthForm::Aroid)),
    en("colocasia-esculenta", "Taro", &["Elephant Ear", "Colocasia esculenta"], Some(GrowthForm::Aroid)),
    en("calathea-medallion", "Medallion Calathea", &["Goeppertia roseopicta 'Medallion'", "Calathea roseopicta"], Some(GrowthForm::Foliage))
        .notes("Only distilled or rain water (fluoride/salts -> brown edges). Bright indirect light, humidity above 60 %, evenly moist without waterlogging. Leaves curled up in the evening = normal. Feed weakly every 4 weeks. Repotting: every 1-2 years in spring, loose humus-rich soil, rather shallow pot.").signs("Brown crispy leaf edges = dry air or tap water; curled leaves = thirst/heat; yellow leaves = waterlogging; pale leaves = too little light."),
    en("calathea-lancifolia", "Rattlesnake Plant", &["Calathea lancifolia", "Goeppertia lancifolia"], Some(GrowthForm::Foliage))
        .notes("Only distilled or rain water (fluoride/salts -> brown leaves). Bright indirect light, humidity above 60 %, evenly moist without waterlogging. Leaves curled up in the evening = normal. Feed weakly every 4 weeks. Repotting: every 1-2 years in spring, loose humus-rich soil, rather shallow pot.")
        .signs("Brown crispy leaf edges = dry air or tap water; curled leaves = thirst/heat; yellow leaves = waterlogging; pale leaves = too little light."),
    en("calathea-zebrina", "Zebra Plant", &["Calathea zebrina", "Goeppertia zebrina"], Some(GrowthForm::Foliage))
        .notes("Only distilled or rain water. Bright indirect light, high humidity, evenly moist without waterlogging; leaves roll up in the evening = normal. Soft water prevents brown edges. Feed weakly every 4 weeks. Repotting: every 1-2 years in spring, loose humus-rich soil, shallow pot.")
        .signs("Brown edges = tap water or dry air; yellow leaves = waterlogging; curled leaves = thirst; pale leaves = too little light."),
    en("ctenanthe-burle-marxii", "Fishbone Prayer Plant", &["Ctenanthe burle-marxii"], Some(GrowthForm::Foliage)),
    en("stromanthe-triostar", "Triostar Stromanthe", &["Stromanthe sanguinea 'Triostar'"], Some(GrowthForm::Foliage))
        .notes("Bright indirect to bright light, no direct midday sun; good light keeps the pink undersides strong. Only distilled or rain water, high humidity, evenly moist without waterlogging. Leaves fold in the evening = normal. Feed weakly every 4 weeks. Repotting: every 1-2 years in spring, loose humus-rich soil.")
        .signs("Brown tips = dry air or tap water; pale leaves = too dark; yellow leaves = waterlogging; curled leaves = thirst."),
    en("dracaena-reflexa", "Song of India", &["Dracaena reflexa"], Some(GrowthForm::Woody)),
    en("dracaena-fragrans", "Corn Plant", &["Dracaena fragrans", "Massangeana"], Some(GrowthForm::Woody))
        .notes("Bright indirect light, tolerates lower light. Fluoride sensitive like all Dracaena: use distilled or rain water. Let the top 4-5 cm dry, then water thoroughly; much less in winter. Wipe leaves occasionally. Feed weakly every 4-6 weeks. Repotting: every 2-3 years in spring, one size up, free-draining soil.")
        .signs("Brown leaf tips = fluoride/salts or dry air; yellow lower leaves = too wet or normal; soft trunk = root rot."),
    en("dracaena-sanderiana", "Lucky Bamboo", &["Dracaena sanderiana"], Some(GrowthForm::Woody)),
    en("aglaonema-silver-bay", "Silver Bay Aglaonema", &["Aglaonema commutatum 'Silver Bay'"], Some(GrowthForm::Foliage))
        .notes("Bright indirect to semi-shade, no direct sun; tolerates lower light. Let the top 2-3 cm dry, then water thoroughly, no waterlogging. Soft/filtered water, normal to high humidity. Water less and stop feeding in winter. Feed weakly every 4-6 weeks. The sap is toxic to pets/children. Repotting: every 1-2 years in spring, one size up, loose soil.")
        .signs("Yellow leaves with wet soil = overwatering; brown edges = dry air or cold; pale leaves = too little light; black soft stems = root rot."),
    en("dieffenbachia-amoena", "Amoena Dieffenbachia", &["Dieffenbachia seguine 'Amoena'", "Dieffenbachia maculata"], Some(GrowthForm::Aroid)),
    en("homalomena-rubescens", "Homalomena", &["Homalomena rubescens"], Some(GrowthForm::Aroid)),
    en("coleus", "Coleus", &["Plectranthus scutellarioides", "Painted Nettle"], Some(GrowthForm::Foliage))
        .notes("Bright to semi-shade, no direct midday sun; strong colours need good light. Keep evenly moist, let the top 1 cm dry, no waterlogging. Pinch shoot tips and flower buds regularly to keep it bushy. Feed weakly every 2 weeks. Toxic to pets. Repotting: every 1-2 years in spring, one size up, loose rich soil; cuttings root easily.")
        .signs("Wilting leaves = thirst; yellow leaves = waterlogging; pale colours and leggy shoots = too little light; brown tips = sunburn or salt."),
    en("hypoestes-phyllostachya", "Polka Dot Plant", &["Flamingo Plant", "Hypoestes phyllostachya"], Some(GrowthForm::Foliage))
        .notes("Bright indirect light, no direct sun; spots fade in too little light. Keep evenly moist, let the top 1 cm dry, no waterlogging. Pinch shoot tips regularly or it becomes long and bare. High humidity helps. Feed weakly every 3-4 weeks. Repotting: every 1-2 years in spring, one size up, loose soil; easy from cuttings.")
        .signs("Wilting leaves = thirst; yellow leaves = waterlogging; pale spots and leggy shoots = too little light; brown tips = dry air."),
    en("pilea-cadierei", "Aluminum Plant", &["Pilea cadierei"], Some(GrowthForm::Foliage)),
    en("hoya-kerrii", "Sweetheart Hoya", &["Hoya kerrii", "Valentine Hoya"], Some(GrowthForm::Succulent))
        .notes("Bright indirect light with some morning/evening sun. Let the substrate dry almost completely between waterings; sweetheart hoya is succulent and tolerates drought better than wetness. Water very sparingly in winter. Feed weakly every 4-6 weeks in summer. Repotting: only every 2-3 years in spring, one size up, very loose soil with perlite.").signs("Wrinkled soft leaves = thirst; yellow dropping leaves = waterlogging; no flowers = too little light; sticky leaves = mealybugs."),
    en("peperomia-argyreia", "Watermelon Peperomia", &["Peperomia argyreia"], Some(GrowthForm::Foliage))
        .notes("Bright indirect light, no direct midday sun. Let the top 1-2 cm dry, then water moderately; small pots and shallow roots, no waterlogging. Do not wet the leaves from above. Feed weakly every 6-8 weeks. Repotting: every 1-2 years in spring, only one size up, loose soil.").signs("Yellow mushy leaves = overwatering; wilted leaves with dry soil = thirst; pale leaves = too little light; brown spots = sunburn or cold."),
    en("phlebodium-aureum", "Blue Star Fern", &["Phlebodium aureum"], Some(GrowthForm::Fern))
        .notes("Bright indirect light, no direct sun. Keep evenly slightly moist, let the surface dry, high humidity; use soft water. Epiphytic species, loose soil with bark and perlite. Feed weakly every 4-6 weeks. Repotting: every 2 years in spring, one size up, airy free-draining soil.").signs("Brown crispy fronds = dry air; yellow fronds = waterlogging; grey limp fronds = dried out; brown spots = sunburn."),
    en("pellaea-rotundifolia", "Button Fern", &["Pellaea rotundifolia"], Some(GrowthForm::Fern)),
    en("polypodium-vulgare", "Common Polypody", &["Polypodium vulgare"], Some(GrowthForm::Fern)),
    en("asplenium-bulbiferum", "Mother Fern", &["Asplenium bulbiferum"], Some(GrowthForm::Fern)),
    en("cyrtomium-falcatum", "Holly Fern", &["Cyrtomium falcatum"], Some(GrowthForm::Fern)),
    en("blechnum-gibbum", "Dwarf Tree Fern", &["Blechnum gibbum"], Some(GrowthForm::Fern)),
    en("microsorum-diversifolium", "Kangaroo Fern", &["Microsorum diversifolium"], Some(GrowthForm::Fern)),
    en("didymochlaena-truncatula", "Mahogany Fern", &["Didymochlaena truncatula"], Some(GrowthForm::Fern)),
    en("chamaerops-humilis", "European Fan Palm", &["Chamaerops humilis"], Some(GrowthForm::Palm)),
    en("trachycarpus-fortunei", "Windmill Palm", &["Chusan Palm", "Trachycarpus fortunei"], Some(GrowthForm::Palm)),
    en("washingtonia-filifera", "California Fan Palm", &["Washingtonia filifera"], Some(GrowthForm::Palm)),
    en("phoenix-canariensis", "Canary Island Date Palm", &["Phoenix canariensis"], Some(GrowthForm::Palm)),
    en("livistona-chinensis", "Chinese Fan Palm", &["Livistona chinensis"], Some(GrowthForm::Palm)),
    en("rhapis-excelsa", "Bamboo Palm", &["Lady Palm", "Rhapis excelsa"], Some(GrowthForm::Palm)),
    en("butia-capitata", "Jelly Palm", &["Butia capitata"], Some(GrowthForm::Palm)),
    en("syagrus-romanzoffiana", "Queen Palm", &["Syagrus romanzoffiana"], Some(GrowthForm::Palm)),
    en("dypsis-lutescens", "Areca Palm", &["Golden Cane Palm", "Chrysalidocarpus lutescens"], Some(GrowthForm::Palm))
        .notes("Bright indirect to sunny light, high humidity; keep evenly moist, let the top 1-2 cm dry, no waterlogging. Use soft water. Feed weakly every 2-4 weeks in summer. Repotting: every 2 years in spring, one size up, loose free-draining soil; keep several stems together.").signs("Brown leaf tips = salts/fluoride or dry air; yellow fronds = too wet; webbing = spider mites; brown lower fronds = normal ageing."),
    en("howea-forsteriana", "Kentia Palm", &["Howea forsteriana"], Some(GrowthForm::Palm))
        .notes("Bright indirect to slightly sunny light, tolerates lower light. Let the top 3 cm dry, then water thoroughly; less in winter. Soft water, shower the fronds occasionally. Feed weakly every 4 weeks. Repotting: every 2-3 years in spring, only one size up, free-draining palm compost, do not plant too deep.").signs("Brown leaf tips = salts/fluoride, dry air or draughts; yellow fronds = too wet or nutrient deficiency; webbing = spider mites; brown lower fronds = normal ageing."),
    en("dendrobium-nobile", "Dendrobium Orchid", &["Dendrobium nobile"], Some(GrowthForm::Orchid))
        .notes("Bright to bright indirect light with some morning/evening sun. In coarse bark/orchid mix, not potting soil. Flush thoroughly weekly in summer and let it drain well; keep cooler, brighter and much drier in autumn/winter (rest for flowering). Feed weakly every 2 weeks, pause during rest. Repotting: every 2-3 years after flowering into fresh bark.")
        .signs("Wilted leathery leaves = thirst or root rot; yellow leaves = too much light; limp canes that do not mature = too warm/too wet in winter; no flowers = missing cool dry rest."),
    en("cymbidium", "Cymbidium", &["Cymbidium hybridum"], Some(GrowthForm::Orchid)),
    en("oncidium", "Dancing Lady Orchid", &["Oncidium"], Some(GrowthForm::Orchid)),
    en("cattleya", "Cattleya", &["Cattleya hybrida"], Some(GrowthForm::Orchid)),
    en("vanda", "Vanda Orchid", &["Vanda"], Some(GrowthForm::Orchid)),
    en("zygopetalum", "Zygopetalum", &["Zygopetalum hybridum"], Some(GrowthForm::Orchid)),
    en("guzmania", "Guzmania", &["Guzmania lingulata", "Scarlet Star"], Some(GrowthForm::Flowering)),
    en("tillandsia", "Air Plant", &["Tillandsia", "Tillandsia ionantha"], Some(GrowthForm::Foliage))
        .notes("Air plant without soil: bright to bright indirect light, good air movement, no harsh midday sun. Soak about weekly for 20-30 minutes in soft water, then drain upside down thoroughly (no water trapped in the rosette). Mist/soak less in winter. Feed extremely diluted orchid fertiliser every 4-6 weeks. Repotting: do not pot in soil; divide or mount on fresh wood/substrate every 1-2 years.")
        .signs("Dried curled leaves = too little water; black mushy base = water in the rosette/too long wet; pale leaves = too much sun; brown tips = salt or dry air."),
    en("aechmea", "Silver Vase Bromeliad", &["Aechmea fasciata"], Some(GrowthForm::Flowering)),
    en("neoregelia", "Blushing Bromeliad", &["Neoregelia carolinae"], Some(GrowthForm::Foliage)),
    en("vriesea", "Flaming Sword Bromeliad", &["Vriesea splendens"], Some(GrowthForm::Flowering)),
    en("cryptanthus", "Earth Star", &["Cryptanthus bivittatus"], Some(GrowthForm::Foliage)),
    en("aeonium", "Aeonium", &["Aeonium arboreum"], Some(GrowthForm::Succulent)),
    en("pachyphytum-oviferum", "Moonstones", &["Pachyphytum oviferum"], Some(GrowthForm::Succulent)),
    en("cotyledon-orbiculata", "Pig's Ear", &["Cotyledon orbiculata"], Some(GrowthForm::Succulent)),
    en("curio-rowleyanus", "String of Pearls", &["Senecio rowleyanus", "Curio rowleyanus"], Some(GrowthForm::Succulent))
        .notes("Bright to full sun, but protect from harsh midday sun. Pea-shaped leaves store water: let the substrate dry completely between waterings, in winter only every 4-6 weeks. Shallow pots, very free-draining cactus mix, no waterlogging. Do not keep leaves wet for long. Feed 2-3 times in the growing season with succulent fertiliser. Toxic to pets. Repotting: every 2 years in spring into mineral substrate; cuttings root easily.")
        .signs("Wrinkled shrunken leaves = thirst; soft glassy leaves = overwatering; long bare stems = too little light; leaf drop with wetness = root rot."),
    en("ceropegia-woodii", "String of Hearts", &["Ceropegia woodii"], Some(GrowthForm::Succulent))
        .notes("Bright to bright indirect light with some morning/evening sun. Succulent trailing stems with heart-shaped leaves: let the substrate dry completely between waterings, then water thoroughly; only sparingly in winter. Shallow wide pots and loose cactus mix. Feed 2-3 times in the growing season with succulent fertiliser. Repotting: every 2 years in spring into mineral substrate; tubers/cuttings can be separated.")
        .signs("Soft, glassy leaves = overwatering; thin wrinkled leaves = thirst; long bare stems = too little light; brown spots = sunburn."),
    en("dischidia-ruscifolia", "Million Hearts", &["Dischidia ruscifolia"], Some(GrowthForm::Foliage)),
    en("euphorbia-milii", "Crown of Thorns", &["Euphorbia milii"], Some(GrowthForm::Succulent)),
    en("euphorbia-trigona", "African Milk Tree", &["Euphorbia trigona"], Some(GrowthForm::Succulent)),
    en("hylocereus-undatus", "Dragon Fruit Cactus", &["Hylocereus undatus", "Pitaya"], Some(GrowthForm::Cactus)),
    en("opuntia-microdasys", "Bunny Ears Cactus", &["Opuntia microdasys"], Some(GrowthForm::Cactus))
        .notes("Full sun and very bright. Water only when the substrate is completely dry, then soak and let it dry out fully; almost no water in winter. Mineral cactus substrate, good drainage. Do not touch the fine glochids (skin irritation), wear gloves when handling. Feed 1-2 times in the growing season with cactus fertiliser. Repotting: every 3-4 years in spring, only one size up, with gloves; keep dry for a week afterwards.")
        .signs("Soft black spots = rot; shrunken thin pads = thirst; yellow elongated growth = too little light; dropping pads = cold or wetness."),
    en("mammillaria-elongata", "Ladyfinger Cactus", &["Mammillaria elongata"], Some(GrowthForm::Cactus)),
    en("echinopsis-chamaecereus", "Peanut Cactus", &["Echinopsis chamaecereus", "Chamaecereus silvestrii"], Some(GrowthForm::Cactus)),
    en("aloe-juvenna", "Tiger Tooth Aloe", &["Aloe juvenna"], Some(GrowthForm::Succulent)),
    en("sedum-adolphi", "Golden Sedum", &["Sedum adolphi"], Some(GrowthForm::Succulent)),
    en("echeveria-pulvinata", "Chenille Plant Echeveria", &["Echeveria pulvinata"], Some(GrowthForm::Succulent)),
    en("sansevieria-cylindrica", "Cylindrical Snake Plant", &["Dracaena angolensis", "Sansevieria cylindrica"], Some(GrowthForm::Succulent))
        .notes("Very bright to sunny, tolerates partial shade. Water only when the substrate is completely dry; in winter only every 4-8 weeks. Use soft or distilled water. Feed at half strength only in the growing season. Repotting: every 3-4 years in spring, shallow pot with cactus mix, only one size up.").signs("Soft, yellow or folded leaves = overwatering/root rot; wrinkled leaves = thirst; brown tips = irregular watering or tap water."),
    en("rhipsalis-baccifera", "Mistletoe Cactus", &["Rhipsalis baccifera"], Some(GrowthForm::Cactus))
        .notes("Bright indirect light, no direct midday sun. As an epiphytic cactus keep evenly slightly moist, let the surface dry, no waterlogging; high humidity. Use soft water. Feed weakly every 4-6 weeks. Repotting: every 2 years in spring, one size up, loose bark/cactus mix.").signs("Yellow mushy stems = waterlogging; thin wrinkled stems = thirst; reddish colour = too much sun; no branching = too little light."),
    en("camellia-japonica", "Camellia", &["Camellia japonica"], Some(GrowthForm::Woody))
        .notes("Bright indirect to bright light, protect from harsh midday sun in summer; a cool winter rest (about 5-12 °C) promotes flowering. Acidic, humus-rich, free-draining and evenly moist soil; use rain/filtered water. Do not dry out completely, no waterlogging. Feed acidic fertiliser every 4 weeks in spring/summer, pause in winter. Repotting: every 2-3 years after flowering in spring into acidic camellia/rhododendron soil.")
        .signs("Yellow leaves with green veins = lime deficiency; bud drop = dryness, heat or moving; brown edges = sunburn/wind; dark spots = waterlogging or fungus."),
    en("gardenia-jasminoides", "Gardenia", &["Gardenia jasminoides"], Some(GrowthForm::Woody))
        .notes("Bright indirect to bright light, no direct midday sun; cool nights encourage buds. Acidic, free-draining, evenly moist soil, high humidity. Lime sensitive: use rain or filtered water. While flowering feed acidic (iron) fertiliser every 2 weeks, pause in winter. Toxic to pets. Repotting: every 2 years in spring into acidic rhododendron soil, do not break the root ball.")
        .signs("Yellow leaves with green veins = iron deficiency/lime; bud drop = dryness, draughts or moving; brown tips = dry air; yellow leaves with wet soil = waterlogging."),
    en("jasminum-sambac", "Arabian Jasmine", &["Jasminum sambac"], Some(GrowthForm::Woody)),
    en("bougainvillea", "Bougainvillea", &["Bougainvillea glabra"], Some(GrowthForm::Woody))
        .notes("Full sun, at least 5-6 hours of direct sun; the sunnier, the richer the flowering. Let the substrate dry between waterings, then water thoroughly; cooler and sparser in winter. Too much water only encourages leaves. In growth and flowering feed every 2-3 weeks with more phosphorus/potassium. Prune after flowering. The sap irritates skin/mucous membranes. Repotting: every 2 years in spring, one size up, free-draining soil.")
        .signs("Few flowers and lots of leaves = too little sun or too much water; yellow leaves = waterlogging; leaf drop = cold/draughts or drought stress; brown tips = salt."),
    en("dipladenia", "Dipladenia", &["Mandevilla sanderi", "Mandevilla"], Some(GrowthForm::Woody)),
    en("pelargonium", "Geranium", &["Pelargonium zonale", "Zonal Geranium"], Some(GrowthForm::Flowering)),
    en("fuchsia", "Fuchsia", &["Fuchsia hybrida"], Some(GrowthForm::Flowering))
        .notes("Bright indirect to semi-shade, protect from hot midday sun. Keep evenly moist, let the top 1-2 cm dry, no waterlogging; a cooler spot helps against bud drop. Remove spent blooms regularly. Feed weakly every 1-2 weeks while flowering. Repotting: every 1-2 years in spring, one size up, loose humus-rich soil.")
        .signs("Bud drop = heat, dryness or moving; yellow leaves = waterlogging; brown edges = sunburn or dry air; pale leaves and no flowers = too little light."),
    en("petunia", "Petunia", &["Petunia x hybrida"], Some(GrowthForm::Flowering)),
    en("hydrangea", "Hydrangea", &["Hydrangea macrophylla"], Some(GrowthForm::Flowering)),
    en("azalea", "Azalea", &["Rhododendron simsii", "Indoor Azalea"], Some(GrowthForm::Woody))
        .notes("Bright indirect to bright light, cool and airy, no direct midday sun. Acidic, evenly moist, airy soil; never let it dry out completely, no waterlogging. Lime sensitive: use rain or filtered water. High humidity helps. While flowering feed acidic fertiliser every 2-3 weeks, then pause. Toxic to pets. Repotting: after flowering in spring into acidic rhododendron soil, keep the root ball intact.")
        .signs("Bud or leaf drop = dryness, heat or draughts; yellow leaves with green veins = lime deficiency; brown tips = dry air; wilting leaves with wet soil = root rot."),
    en("clivia", "Clivia", &["Clivia miniata", "Natal Lily"], Some(GrowthForm::Flowering))
        .notes("Bright indirect to semi-shade, tolerates low light, no direct sun. Let the top 2-3 cm dry, then water thoroughly; keep cooler (about 10-15 °C) and drier in autumn/winter so flower buds form. Too much water in winter prevents flowering. Feed weakly every 4-6 weeks in spring/summer. Toxic to pets. Repotting: only every 3-4 years in spring, one size up, loose soil; flowers best when root-bound.")
        .signs("Yellow mushy leaves = waterlogging; brown leaf tips = dry air or salt; no flowers = winter too warm or too wet; curled leaves = thirst."),
    en("sinningia", "Gloxinia", &["Sinningia speciosa"], Some(GrowthForm::Flowering)),
    en("rosa", "Indoor Rose", &["Rosa hybrida", "Miniature Rose"], Some(GrowthForm::Woody)),
    en("oleander", "Oleander", &["Nerium oleander"], Some(GrowthForm::Woody)),
    en("schefflera-actinophylla", "Umbrella Tree", &["Schefflera actinophylla"], Some(GrowthForm::Woody)),
    en("ficus-microcarpa", "Ginseng Ficus", &["Ficus microcarpa", "Indian Laurel"], Some(GrowthForm::Woody))
        .notes("Bright to bright indirect light, protect from draughts and cold. Let the top 2-3 cm dry, then water thoroughly; less in winter. Tolerates pruning well, wipe leaves occasionally. Feed weakly every 3-4 weeks in summer. The sap irritates skin and is toxic to pets. Repotting: every 2 years in spring, one size up, heavy loose soil.").signs("Yellow leaves with wet soil = too much water; leaf drop = draughts, cold or change of location; curled leaves = thirst; bare shoots = too little light."),
    en("lavendel", "Lavender", &["Lavandula angustifolia"], Some(GrowthForm::Herb)),
    en("echinacea-purpurea", "Purple Coneflower", &["Echinacea purpurea"], Some(GrowthForm::Flowering)),
    en("calendula", "Pot Marigold", &["Calendula officinalis"], Some(GrowthForm::Flowering)),
    en("aloysia-citrodora", "Lemon Verbena", &["Aloysia citrodora", "Lippia citriodora"], Some(GrowthForm::Herb)),
    en("cymbopogon-citratus", "Lemongrass", &["Cymbopogon citratus"], Some(GrowthForm::Herb)),
    en("fragaria", "Garden Strawberry", &["Fragaria x ananassa"], Some(GrowthForm::Vegetable)),
    en("olea-europaea", "Olive Tree", &["Olea europaea"], Some(GrowthForm::Woody)),
    en("laurus-nobilis", "Bay Laurel", &["Laurus nobilis", "Sweet Bay"], Some(GrowthForm::Woody)),
];
