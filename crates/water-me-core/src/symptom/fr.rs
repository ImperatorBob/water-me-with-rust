use super::Text;

pub const DISCLAIMER: &str = "Des pistes d'auto-évaluation, pas un diagnostic à distance. En cas d'atteinte grave ou incertaine, demandez conseil à une pépinière ou à un spécialiste.";

pub const TEXTS: &[Text] = &[
    Text {
        title: "Feuilles jaunes",
        signs: &[
            "Les feuilles âgées du bas jaunissent uniformément",
            "Les jeunes feuilles restent vertes ou paraissent pâles",
            "Sur terre mouillée, les feuilles se flétrissent aussi ou tombent",
        ],
        causes: &[
            "Trop d'eau et un sol compacté, constamment humide",
            "Un manque de nutriments ou une fertilisation mal rythmée",
            "Un manque de lumière, surtout en hiver",
        ],
        actions: &[
            "Vérifier le sol du doigt avant d'arroser et n'arroser qu'une fois sec",
            "Contrôler le dessous des feuilles pour y chercher des ravageurs",
            "Retirer les feuilles jaunes et adapter la fertilisation à la saison de croissance",
        ],
        prevention: &[
            "Utiliser un pot percé et un substrat bien drainant",
            "Choisir un emplacement lumineux à lumière indirecte",
        ],
    },
    Text {
        title: "Pointes brunes",
        signs: &[
            "Les pointes et les bords des feuilles deviennent bruns et secs",
            "Souvent visibles d'abord sur les feuilles les plus âgées",
            "Parfois entourés d'un halo jaune",
        ],
        causes: &[
            "Air de chauffage sec ou humidité trop faible",
            "Sensibilité au fluor ou au chlore de l'eau du robinet",
            "Arrosage irrégulier ou excès de sels d'engrais dans le substrat",
        ],
        actions: &[
            "Couper les pointes atteintes avec des ciseaux propres",
            "Maintenir le sol uniformément humide sans eau stagnante",
            "Passer à une eau filtrée ou laissée à reposer pour les espèces sensibles",
        ],
        prevention: &[
            "Éloigner la plante des radiateurs et des courants d'air",
            "Doser l'engrais avec parcimonie et faire une pause en hiver",
        ],
    },
    Text {
        title: "Feuilles flétries",
        signs: &[
            "Les feuilles tombent mollement et les tiges paraissent souples",
            "Le sol est soit complètement sec, soit détrempé",
            "Après l'arrosage, la plante ne se rétablit pas toujours",
        ],
        causes: &[
            "Sécheresse prolongée",
            "Lésions racinaires dues à une humidité persistante",
            "Accumulation de chaleur ou soleil direct de midi",
        ],
        actions: &[
            "Vérifier le sol et arroser abondamment s'il est sec",
            "Si le sol est mouillé, sortir aussitôt la plante du cache-pot et la laisser égoutter",
            "Placer temporairement la plante dans un endroit plus ombragé et aéré",
        ],
        prevention: &[
            "Adapter le rythme d'arrosage à la taille du pot, à l'emplacement et à la saison",
            "Garder le trou de drainage dégagé et retirer l'eau excédentaire",
        ],
    },
    Text {
        title: "Pourriture racinaire et excès d'eau",
        signs: &[
            "Le sol sent le moisi, les racines sont brunes, molles ou visqueuses",
            "Les feuilles se flétrissent malgré une terre humide",
            "La base de la tige paraît sombre et molle",
        ],
        causes: &[
            "Terre constamment humide et absence de drainage",
            "Pot sans trou de drainage ou trop grand",
            "Eau froide à basses températures",
        ],
        actions: &[
            "Dépoter la plante et couper les racines molles et brunes",
            "Replanter les racines saines dans un substrat frais et drainant",
            "Arroser prudemment les jours suivants et ne pas fertiliser",
        ],
        prevention: &[
            "N'arroser que lorsque la terre est sèche en profondeur aussi",
            "Utiliser des pots percés et un substrat aéré",
        ],
    },
    Text {
        title: "Acariens (araignées rouges)",
        signs: &[
            "Fins filaments sur le dessous des feuilles et aux extrémités des pousses",
            "Fines mouchetures claires, puis décoloration grise ou brun jaunâtre",
            "L'infestation s'aggrave en air sec et chaud",
        ],
        causes: &[
            "Air sec et emplacements chauds",
            "Introduction avec de nouvelles plantes",
            "Plantes affaiblies par des erreurs de soins",
        ],
        actions: &[
            "Isoler la plante et rincer soigneusement le dessous des feuilles à l'eau",
            "Retirer les feuilles atteintes",
            "En cas d'infestation forte, utiliser un produit homologué contre les acariens",
        ],
        prevention: &[
            "Augmenter l'humidité et ne pas laisser la plante trop sécher",
            "Mettre les nouvelles plantes en quarantaine avant de les installer",
        ],
    },
    Text {
        title: "Moucherons du terreau",
        signs: &[
            "De petits moucherons sombres volent au-dessus de la terre",
            "Larves blanches et fines dans la terre humide",
            "La plante s'étiole et les racines peuvent être abîmées",
        ],
        causes: &[
            "Terre constamment humide et engrais organique",
            "Humidité dans le cache-pot ou la soucoupe",
            "Introduction avec un terreau contaminé",
        ],
        actions: &[
            "Laisser sécher la surface et poser des pièges collants jaunes",
            "Rempoter la plante atteinte ou retirer la couche supérieure de terre",
            "Si besoin, utiliser des auxiliaires comme des acariens prédateurs ou des nématodes",
        ],
        prevention: &[
            "Laisser la terre sécher entre deux arrosages",
            "Vider régulièrement le cache-pot et la soucoupe",
        ],
    },
    Text {
        title: "Cochenilles farineuses",
        signs: &[
            "Petites masses blanches cotonneuses dans les aisselles et sur les tiges",
            "Miellat collant sur les feuilles",
            "La croissance s'arrête et les feuilles se décolorent",
        ],
        causes: &[
            "Introduction avec de nouvelles plantes ou des fleurs coupées",
            "Conditions favorables dans des pièces chaudes et abritées",
            "Des contrôles irréguliers laissent passer un début d'infestation",
        ],
        actions: &[
            "Tamponner délicatement les zones atteintes avec un coton-tige et un peu d'alcool",
            "Rincer soigneusement la plante à l'eau tiède",
            "En cas d'infestation forte, utiliser un produit phytosanitaire ou des auxiliaires",
        ],
        prevention: &[
            "Isoler les nouvelles plantes et les observer pendant plusieurs semaines",
            "Vérifier particulièrement les aisselles des feuilles",
        ],
    },
    Text {
        title: "Cochenilles à bouclier",
        signs: &[
            "Boucliers bruns ou clairs, bien fixés sur les tiges et les feuilles",
            "Surface des feuilles collante et dépôt noirâtre",
            "Les feuilles jaunissent et tombent",
        ],
        causes: &[
            "Introduction avec de nouvelles plantes",
            "Emplacements chauds et abrités",
            "Longue période de multiplication sans contrôle",
        ],
        actions: &[
            "Retirer les boucliers avec un chiffon doux ou une brosse à dents",
            "Tailler les feuilles et pousses atteintes",
            "En cas d'infestation forte, utiliser un produit phytosanitaire ou des auxiliaires",
        ],
        prevention: &[
            "Contrôler régulièrement si les feuilles sont collantes",
            "Isoler les nouvelles plantes avant de les regrouper",
        ],
    },
    Text {
        title: "Thrips (insectes)",
        signs: &[
            "Taches argentées et striées sur les feuilles et les fleurs",
            "Petits insectes allongés ou points noirs de déjections",
            "Les feuilles et les fleurs se déforment",
        ],
        causes: &[
            "Air sec et chaud et emplacements abrités",
            "Introduction avec de nouvelles plantes ou des fleurs",
            "Infestation passée inaperçue dans les aisselles",
        ],
        actions: &[
            "Isoler la plante et couper les feuilles ou fleurs atteintes",
            "Rincer le dessous des feuilles à l'eau",
            "En cas d'infestation forte, utiliser un produit homologué ou des auxiliaires",
        ],
        prevention: &[
            "Améliorer l'humidité et contrôler bien les plantes",
            "Surveiller les nouvelles plantes avant de les installer",
        ],
    },
    Text {
        title: "Pucerons",
        signs: &[
            "Pucerons verts, clairs ou noirs sur les pousses et le dessous des feuilles",
            "Miellat collant et visite de fourmis",
            "Les jeunes feuilles sont recroquevillées ou rabougries",
        ],
        causes: &[
            "Croissance tendre et riche en nutriments",
            "Introduction de l'extérieur ou avec de nouvelles plantes",
            "Absence de prédateurs naturels à l'intérieur",
        ],
        actions: &[
            "Rincer l'infestation avec un jet d'eau soutenu",
            "Couper les extrémités de pousses fortement atteintes",
            "En cas d'infestation forte, utiliser un produit phytosanitaire ou des auxiliaires",
        ],
        prevention: &[
            "Ne pas fertiliser trop copieusement les plantes",
            "Contrôler régulièrement les nouvelles plantes et celles des fenêtres",
        ],
    },
    Text {
        title: "Coup de soleil",
        signs: &[
            "Taches soudaines pâles, décolorées ou brunes du côté ensoleillé",
            "Les taches sont généralement sèches et nettement délimitées",
            "Les jeunes feuilles ou celles récemment déplacées sont surtout touchées",
        ],
        causes: &[
            "Passage soudain de l'ombre au soleil direct de midi",
            "Tissus jeunes après la pousse ou le rempotage",
            "Accumulation de chaleur derrière une vitre",
        ],
        actions: &[
            "Sortir immédiatement la plante du soleil direct",
            "Ne retirer les feuilles abîmées que si elles pourrissent ou gênent",
            "Après le déplacement, habituer la plante lentement à plus de lumière",
        ],
        prevention: &[
            "Changer d'emplacement progressivement sur plusieurs jours",
            "Ne pas placer les espèces d'ombre derrière une vitre exposée au sud",
        ],
    },
    Text {
        title: "Surdose d'engrais",
        signs: &[
            "Croûtes blanches ou anneaux de sel sur la terre et le bord du pot",
            "Les bords des feuilles grillent ou les feuilles flétrissent malgré une terre humide",
            "Racines grillées ou comprimées",
        ],
        causes: &[
            "Apports d'engrais trop fréquents ou trop concentrés",
            "Fertilisation en hiver ou pendant le repos de la plante",
            "Résidus d'engrais dans le substrat sans rinçage",
        ],
        actions: &[
            "Rincer abondamment à l'eau claire la terre récemment fertilisée",
            "En cas de dégâts importants, dépoter et retirer une partie de l'ancienne terre",
            "Suspendre temporairement la fertilisation",
        ],
        prevention: &[
            "Ne doser l'engrais que pendant la saison de croissance et selon l'emballage",
            "Respecter l'intervalle d'arrosage avant le prochain apport",
        ],
    },
    Text {
        title: "Carence en nutriments",
        signs: &[
            "Les feuilles paraissent globalement pâles et la plante pousse faiblement",
            "Les feuilles âgées ou jeunes se décolorent différemment selon le nutriment",
            "Presque pas de nouvelles pousses sur une longue période",
        ],
        causes: &[
            "Fertilisation trop rare ou substrat épuisé",
            "pH inadapté qui bloque les nutriments",
            "Lésions racinaires qui empêchent l'absorption",
        ],
        actions: &[
            "Vérifier la phase de croissance et la dernière date de fertilisation",
            "Commencer avec un engrais complet faiblement dosé selon l'emballage",
            "En cas de suspicion de lésions racinaires, contrôler d'abord les racines",
        ],
        prevention: &[
            "Utiliser un programme de fertilisation adapté pendant la croissance",
            "Contrôler régulièrement le substrat et le renouveler à temps",
        ],
    },
    Text {
        title: "Tiges longues et fines",
        signs: &[
            "Grands espaces entre les feuilles, les tiges deviennent fines et longues",
            "La plante s'incline vers une fenêtre lumineuse",
            "Les fleurs et les feuilles restent petites",
        ],
        causes: &[
            "Manque de lumière, surtout en hiver",
            "Emplacement trop chaud sans luminosité suffisante",
            "Trop d'engrais par rapport à la lumière",
        ],
        actions: &[
            "Choisir un endroit plus lumineux ou utiliser une lampe horticole",
            "Tailler les tiges devenues longues",
            "Favoriser une croissance compacte et prélever des boutures de remplacement",
        ],
        prevention: &[
            "Tourner régulièrement la plante et lui donner assez de lumière",
            "Adapter la fertilisation à la lumière et à la phase de croissance",
        ],
    },
    Text {
        title: "Chute des feuilles",
        signs: &[
            "Beaucoup de feuilles tombent en peu de temps",
            "Souvent d'abord des feuilles vertes, parfois avec une zone jaune au pétiole",
            "Chez certaines espèces, soudainement après un changement de place",
        ],
        causes: &[
            "Changement soudain de lumière, de température ou de courant d'air",
            "Humidité très variable ou stress de sécheresse",
            "Adaptation à un nouvel endroit après l'achat",
        ],
        actions: &[
            "Stabiliser l'emplacement et éviter courants d'air et proximité des radiateurs",
            "Garder la terre uniformément humide, sans la détremper",
            "Observer la plante et ne fertiliser de nouveau qu'après le rétablissement",
        ],
        prevention: &[
            "Éviter les changements d'emplacement, surtout pendant la croissance",
            "Rechercher des conditions régulières lors de l'achat",
        ],
    },
    Text {
        title: "Chute des boutons",
        signs: &[
            "Les boutons floraux jaunissent ou brunissent et tombent",
            "Même de petits boutons dessèchent avant l'ouverture",
            "Les feuilles peuvent être flétries en même temps",
        ],
        causes: &[
            "Sécheresse ou excès d'eau pendant la formation des boutons",
            "Changement soudain de lumière ou de température",
            "Humidité trop faible ou courants d'air",
        ],
        actions: &[
            "Maintenir l'emplacement stable et arroser régulièrement",
            "Éloigner l'air sec des radiateurs et les courants d'air",
            "Aucun changement d'emplacement avant la floraison",
        ],
        prevention: &[
            "Pendant la formation des boutons, veiller particulièrement à des conditions stables",
            "Vérifier le besoin en eau dans la terre plutôt que d'arroser au calendrier",
        ],
    },
];
