use super::Text;

pub const DISCLAIMER: &str = "Guidance for your own assessment, not a remote diagnosis. For severe or unclear problems, ask a plant nursery or horticultural adviser.";

pub const TEXTS: &[Text] = &[
    Text {
        title: "Yellow leaves",
        signs: &[
            "Older, lower leaves turn evenly yellow",
            "Young leaves stay green or look pale",
            "With wet soil the leaves may also wilt or drop",
        ],
        causes: &[
            "Too much water and compacted, constantly wet soil",
            "A lack of nutrients or fertilizing on the wrong rhythm",
            "Too little light, especially in winter",
        ],
        actions: &[
            "Check the soil with a finger before watering and only water once it has dried out",
            "Inspect leaf undersides for pests",
            "Remove yellow leaves and adjust fertilizing to the growing season",
        ],
        prevention: &[
            "Use a pot with a drainage hole and a well-draining substrate",
            "Choose a bright spot with indirect light",
        ],
    },
    Text {
        title: "Brown leaf tips",
        signs: &[
            "Leaf tips and edges turn dry and brown",
            "Often visible first on the oldest leaves",
            "Sometimes a yellow halo surrounds the brown patch",
        ],
        causes: &[
            "Dry heating air or humidity that is too low",
            "Sensitivity to fluoride or chlorine in tap water",
            "Irregular watering or too much fertilizer salt in the substrate",
        ],
        actions: &[
            "Trim the affected tips with clean scissors",
            "Keep the soil evenly moist without letting water stand",
            "Switch sensitive species to filtered or standing water",
        ],
        prevention: &[
            "Keep the plant away from radiators and draughts",
            "Dose fertilizer sparingly and pause in winter",
        ],
    },
    Text {
        title: "Wilting leaves",
        signs: &[
            "Leaves hang limply and stems feel soft",
            "The soil is either bone dry or soaking wet",
            "After watering, the plant does not always recover",
        ],
        causes: &[
            "Prolonged dryness",
            "Root damage from persistent wetness",
            "Heat build-up or direct midday sun",
        ],
        actions: &[
            "Check the soil and water thoroughly if it is dry",
            "If the soil is wet, take the plant out of its cachepot immediately and let it drain",
            "Move the plant temporarily to a shadier, airier spot",
        ],
        prevention: &[
            "Match the watering rhythm to pot size, location and season",
            "Keep the drainage hole clear and remove excess water",
        ],
    },
    Text {
        title: "Root rot and waterlogging",
        signs: &[
            "The soil smells musty and roots are brown, soft or slimy",
            "Leaves wilt despite wet soil",
            "The base of the stem looks dark and soft",
        ],
        causes: &[
            "Constantly wet soil and missing drainage",
            "A pot without a drainage hole or one that is too large",
            "Cold water at low temperatures",
        ],
        actions: &[
            "Unpot the plant and trim away soft and brown roots",
            "Plant healthy roots in fresh, well-draining substrate",
            "Water cautiously on the following days and do not fertilize",
        ],
        prevention: &[
            "Only water when the soil has dried out at depth too",
            "Use pots with drainage holes and an airy substrate",
        ],
    },
    Text {
        title: "Spider mites",
        signs: &[
            "Fine webbing on leaf undersides and shoot tips",
            "Pale speckles, later grey or yellowish-brown discoloration",
            "Infestation spreads in dry, warm air",
        ],
        causes: &[
            "Dry air and warm locations",
            "Hitchhiking in on new plants",
            "Weakened plants after care mistakes",
        ],
        actions: &[
            "Isolate the plant and rinse leaf undersides thoroughly with water",
            "Remove infested leaves",
            "For severe infestations use an approved product against spider mites",
        ],
        prevention: &[
            "Raise the humidity and do not let the plant get too dry",
            "Quarantine and check new plants before placing them",
        ],
    },
    Text {
        title: "Fungus gnats",
        signs: &[
            "Small dark flies hover above the soil",
            "White, thin larvae in moist soil",
            "The plant stalls and roots may be damaged",
        ],
        causes: &[
            "Constantly moist soil and organic fertilizer",
            "Moisture in the cachepot or saucer",
            "Hitchhiking in on contaminated soil",
        ],
        actions: &[
            "Let the soil surface dry and set up yellow sticky traps",
            "Repot the affected plant or remove the top layer of soil",
            "If needed, use beneficials such as predatory mites or nematodes",
        ],
        prevention: &[
            "Let the soil dry between waterings",
            "Empty cachepots and saucers regularly",
        ],
    },
    Text {
        title: "Mealybugs",
        signs: &[
            "White, cotton-like clumps in leaf axils and on stems",
            "Sticky honeydew on the leaves",
            "Growth stalls and leaves discolour",
        ],
        causes: &[
            "Hitchhiking in on new plants or cut flowers",
            "Favourable conditions in warm, sheltered rooms",
            "Irregular checks make early infestations easy to miss",
        ],
        actions: &[
            "Carefully dab affected spots with a cotton swab and a little alcohol",
            "Rinse the plant thoroughly with lukewarm water",
            "For severe infestations use plant protection products or beneficials",
        ],
        prevention: &[
            "Isolate new plants and watch them for several weeks",
            "Check leaf axils specifically during inspections",
        ],
    },
    Text {
        title: "Scale insects",
        signs: &[
            "Brown or pale, firmly attached scales on stems and leaves",
            "Sticky leaf surfaces and a sooty coating",
            "Leaves turn yellow and drop",
        ],
        causes: &[
            "Hitchhiking in on new plants",
            "Sheltered, warm locations",
            "A long reproduction period without checks",
        ],
        actions: &[
            "Remove the scales with a soft cloth or toothbrush",
            "Cut back infested leaves and shoots",
            "For severe infestations use plant protection products or beneficials",
        ],
        prevention: &[
            "Check plants regularly for sticky leaves",
            "Isolate new plants before grouping them together",
        ],
    },
    Text {
        title: "Thrips",
        signs: &[
            "Silvery streak-like patches on leaves and flowers",
            "Small, elongated insects or dark droppings",
            "Leaves and flowers become deformed",
        ],
        causes: &[
            "Dry, warm air and sheltered locations",
            "Hitchhiking in on new plants or flowers",
            "Overlooked infestations in leaf axils",
        ],
        actions: &[
            "Isolate the plant and cut off infested leaves or flowers",
            "Rinse leaf undersides with water",
            "For severe infestations use an approved product or beneficials",
        ],
        prevention: &[
            "Improve humidity and inspect plants carefully",
            "Watch new plants before placing them",
        ],
    },
    Text {
        title: "Aphids",
        signs: &[
            "Green, pale or black aphids on shoot tips and leaf undersides",
            "Sticky honeydew and ants visiting",
            "Young leaves are curled or stunted",
        ],
        causes: &[
            "Nutrient-rich, soft growth",
            "Hitchhiking in from outside or via new plants",
            "A lack of natural predators indoors",
        ],
        actions: &[
            "Rinse the infestation off with a strong jet of water",
            "Cut off heavily infested shoot tips",
            "For severe infestations use plant protection products or beneficials",
        ],
        prevention: &[
            "Do not fertilize plants too heavily",
            "Check new plants and window plants regularly",
        ],
    },
    Text {
        title: "Sunburn",
        signs: &[
            "Sudden pale, bleached or brown spots on the sunny side",
            "Spots are usually dry and sharply defined",
            "Young or recently moved leaves are affected most",
        ],
        causes: &[
            "A sudden move from shade into direct midday sun",
            "Young tissue after new growth or repotting",
            "Heat build-up behind glass",
        ],
        actions: &[
            "Move the plant out of direct sun immediately",
            "Only remove damaged leaves if they rot or get in the way",
            "Acclimatize the plant slowly to brighter light after moving it",
        ],
        prevention: &[
            "Change locations gradually over several days",
            "Do not place shade-loving species behind south-facing glass",
        ],
    },
    Text {
        title: "Overfertilization",
        signs: &[
            "White crusts or salt rings on the soil and pot rim",
            "Leaf edges burn or leaves wilt despite wet soil",
            "Burned or stunted roots",
        ],
        causes: &[
            "Fertilizing too often or with too high a dose",
            "Fertilizing in winter or while the plant is resting",
            "Fertilizer residues in the substrate without flushing",
        ],
        actions: &[
            "Flush the recently fertilized soil thoroughly with clear water",
            "For severe damage, unpot and remove some of the old soil",
            "Stop fertilizing for now",
        ],
        prevention: &[
            "Dose fertilizer only during the growing season and according to the label",
            "Respect the watering interval before the next feed",
        ],
    },
    Text {
        title: "Nutrient deficiency",
        signs: &[
            "Leaves look pale overall and the plant grows only weakly",
            "Older or young leaves discolour differently depending on the nutrient",
            "Hardly any new growth over a longer period",
        ],
        causes: &[
            "Fertilizing too rarely or exhausted substrate",
            "An incorrect pH value that locks up nutrients",
            "Root damage that prevents uptake",
        ],
        actions: &[
            "Check the growth phase and the last fertilizing date",
            "Start with a weakly dosed complete fertilizer according to the label",
            "If root damage is suspected, check the roots first",
        ],
        prevention: &[
            "Use a suitable fertilizing schedule during the growing season",
            "Check the substrate regularly and renew it in good time",
        ],
    },
    Text {
        title: "Long, thin shoots",
        signs: &[
            "Large gaps between leaves, shoots become thin and long",
            "The plant leans towards a bright window",
            "Flowers and leaves stay small",
        ],
        causes: &[
            "Too little light, especially in winter",
            "A location that is too warm without enough brightness",
            "Too much fertilizer relative to the light",
        ],
        actions: &[
            "Choose a brighter spot or use a grow light",
            "Cut back shoots that have grown long",
            "Encourage compact growth and take cuttings as replacements",
        ],
        prevention: &[
            "Rotate the plant regularly and give it enough light",
            "Match fertilizing to light and growth phase",
        ],
    },
    Text {
        title: "Leaf drop",
        signs: &[
            "Many leaves fall within a short time",
            "Often green leaves at first, sometimes with a yellow zone at the stalk",
            "In some species suddenly after a change of location",
        ],
        causes: &[
            "A sudden change in light, temperature or draught",
            "Sharply fluctuating moisture or drought stress",
            "Adjusting to a new spot after purchase",
        ],
        actions: &[
            "Stabilize the location and avoid draughts and proximity to radiators",
            "Keep the soil evenly moist, do not flood it",
            "Observe the plant and only fertilize again after it recovers",
        ],
        prevention: &[
            "Avoid moving the plant, especially during the growing season",
            "Look for consistent conditions when buying",
        ],
    },
    Text {
        title: "Bud drop",
        signs: &[
            "Flower buds turn yellow or brown and fall off",
            "Even small buds dry out before opening",
            "Leaves may droop at the same time",
        ],
        causes: &[
            "Dryness or waterlogging while buds are forming",
            "A sudden change in light or temperature",
            "Humidity that is too low or draughts",
        ],
        actions: &[
            "Keep the location stable and water evenly",
            "Keep dry air from radiators and draughts away",
            "No changes of location before flowering",
        ],
        prevention: &[
            "Pay particular attention to stable conditions during bud formation",
            "Check the soil for water needs instead of watering by the calendar",
        ],
    },
];
