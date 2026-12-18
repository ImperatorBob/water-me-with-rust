# Pflanzen-Pflegedaten — Recherche

Stand: Dezember 2026. Grundlage für den Arten-Katalog in
`crates/water-me-core/src/catalog.rs` und das automatische Ausfüllen beim
Hinzufügen einer Pflanze. **Alle Werte sind Startwerte und vom Benutzer
überschreibbar** — sie ersetzen keine Prüfung der Erde mit dem Finger.

## Quellen

Hortikulturelle Beratungsstellen und etablierte Ratgeber (keine Foren):

- **RHS** (Royal Horticultural Society): Pflegeanleitungen Bogenhanf, Grünlilie,
  **Samt-Geldbaum** (*Crassula swaziensis* 'Money Maker'), *Tradescantia
  zebrina*; **SANBI PlantZAfrica** (*Crassula swaziensis*); **Succulents
  Network** (*Crassula swaziensis*)
- **New York Botanical Garden**, Mertz Library / Research Guides: Monstera,
  Bogenhanf, Grünlilie, Aloe — Licht, Wasser, Düngung, „What to Watch for"
- **Iowa State University Extension**: Sansevieria („der schnellste Weg, sie zu
  töten, ist Übergießen")
- **Clemson University Extension**: Gummibaum, Pothos
- **University of Wisconsin / Colorado State / Nebraska Extension**:
  Grünlilie, Fluorid-Empfindlichkeit, Wasserqualität
- **The Spruce**, **Scotts Miracle-Gro**, **The Sill**, **Epic Gardening**,
  **Southern Living**, **Martha Stewart**: Gieß-/Düngeintervalle, Symptome
- **University of Georgia / Washington State Extension**: Fluorid, Chlor,
  destilliertes Wasser bei `Dracaena`, `Cordyline`, `Chlorophytum`, `Calathea`

Für **Winterhärte / Frost** (Standort-Modell, siehe unten):

- **RHS Härteskala H1–H7** (`rhs.org.uk` Pflanzenprofile, „hardy in most of the
  UK"): Grundlage für die Bänder in `catalog/hardiness.rs`
- **USDA Plant Hardiness Zone Map** (`planthardiness.ars.usda.gov`): Zonen-
  3–12-Untergrenzen für `zone_min_temp_c()` und als Bezug für Arten mit
  veröffentlichter USDA-Zone
- **NC State Extension** (Yucca, Cordyline, Rosmarin), **Missouri Botanical
  Garden** (Winterhärte/Zonen je Art), **RHS** (Chamaedorea, Aspidistra,
  Yucca), **University of Minnesota / Wisconsin Extension** (Minze, Petersilie,
  Schnittlauch), **Washington State / Penn State Extension** (Sempervivum,
  Aloe, Hibiskus)
- Topf vs. Beet: **RHS** und **Royal Horticultural Society / Gardeners' World**
  weisen einheitlich darauf hin, dass Wurzeln im Topf deutlich früher
  durchfrieren; die App formuliert das als Hinweis, nicht als Verbot.

Für **Special Care** (Aufgaben außer Gießen, siehe unten) zusätzlich dieselben
hortikulturellen Quellen wie für die Pflegehinweise: **RHS** und **NYBG**
(Hauspflanzen-Routinen: Blätter abwischen, Luftfeuchte/Besprühen bei
tropischen Arten, Drehen für gleichmäßiges Licht, Rückschnitt, regelmäßige
Schädlingskontrolle) sowie die bereits in `care_notes` hinterlegten Hinweise
(z. B. Monstera/Gummibaum „Blätter abwischen", Calathea/Maranta hohe
Luftfeuchte, Sukkulenten/Kakteen trocken und sonnig). Die Tasks sind
**Erinnerungs-Vorschläge**, keine starren Pflichtintervalle; die Intervalle
unten sind konservativ gewählt und pro Pflanze änderbar/deaktivierbar.

Für die **Katalogerweiterung** zusätzlich: **NC State** (Dracaena, Syngonium,
Schlumbergera), **Penn State Extension** (Ficus lyrata, Pilea, Holiday Cacti),
**University of Maryland Extension** + **Missouri Botanical Garden** +
**American Orchid Society** (Phalaenopsis), **University of Wisconsin Extension**
(Boston fern, Jade, Tradescantia), **Iowa State** (Hoya, Holiday Cacti, African
Violets), **Clemson HGIC** (Dracaena, Hoya, Waxflowers, Ficus benjamina, Cast
Iron Plant, Indoor Palms, African Violet), **NYBG** (African violet, Ficus
lyrata), **RHS** (Hoya, Aspidistra, Chamaedorea), **UConn / South Dakota State /
Illinois / Minnesota Extension** (Jade, Holiday Cacti), **Brooklyn Botanic Garden**
(ZZ plant), **Virginia Tech / PNW Plant Disease Handbook** (Usambaraveilchen).

## Katalog — Teil 1: die 8 Einträge, die die App ursprünglich kannte

| Art (Key) | Gießen Basis | Sommer | Winter | Düngen | Wasser | Besonderheit |
|---|---|---|---|---|---|---|
| Monstera (`monstera`) | 7 T | ×0,9 | ×2,2 | 14 T | Leitung | 1×/Woche im Sommer, 2–3 Wochen im Winter; Blätter abwischen |
| Bogenhanf (`sansevieria`) | 21 T | ×0,8 | ×1,9 | 60 T | **destilliert** | jetzt *Dracaena trifasciata* → fluoridempfindlich; erst gießen wenn **komplett** trocken |
| Gummibaum (`ficus`) | 9 T | ×0,85 | ×1,9 | 14 T | Leitung | gleichmäßig leicht feucht; Milchsaft reizend / für Tiere giftig |
| Efeutute (`pothos`) | 8 T | ×0,85 | ×1,8 | 30 T | Leitung | obere 1–2 cm antrocknen lassen; vergisst man mal was, verzeiht sie |
| Grünlilie (`spider-plant`) | 7 T | ×0,8 | ×1,6 | 30 T | **destilliert** | Fluorid/Chlor → braune Spitzen; bildet Kindel; schwach düngen |
| Kaktus (`cactus`) | 30 T | ×0,5 | ×1,5 | 90 T | Leitung | Winterruhe Okt–Feb: fast kein Wasser, kein Dünger |
| Einblatt (`peace-lily`) | 6 T | ×0,85 | ×1,7 | 42 T | **destilliert** | hängt dramatisch bei Durst; 6-Wochen-Düngung; hohe Luftfeuchte |
| Aloe Vera (`aloe`) | 21 T | ×0,75 | ×1,8 | 180 T | Leitung | komplett durchtrocknen; 1–2×/Jahr düngen; nicht unter 10 °C |

**Düngung** immer nur in der Wachstumszeit (Frühjahr–Sommer), halbe Dosis;
im Winter pausieren. Succulenten/Kakteen deutlich seltener.

## Erweiterung: 17 weitere Arten (Katalog = 25)

| Art (Key) | Gießen Basis | Sommer / Winter | Düngen | Wasser | Kernpunkt |
|---|---|---|---|---|---|
| Calathea (`calathea`) | 6 T | ×0,8 / ×1,5 | 30 T | **destilliert** | hohe Luftfeuchte, „betende" Blätter |
| Gebetspflanze (`maranta`) | 6 T | ×0,8 / ×1,5 | 30 T | **destilliert** | wie Calathea, Blätter falten sich abends |
| Geigenfeige (`fiddle-leaf-fig`) | 7 T | ×0,85 / ×1,8 | 14 T | Leitung | hasst Standortwechsel, Blattabwurf |
| Drachenbaum (`dragon-tree`) | 12 T | ×0,75 / ×1,8 | 30 T | **destilliert** | `Dracaena` → fluoridempfindlich |
| Glücksfeder (`zz-plant`) | 21 T | ×0,8 / ×2,0 | 60 T | Leitung | Rhizome speichern Wasser, 4–6 Wochen im Winter |
| Ufopflanze (`pilea`) | 7 T | ×0,8 / ×1,6 | 60 T | Leitung | Ableger („Pups"), Topf drehen |
| Geldbaum (`jade-plant`) | 14 T | ×0,7 / ×2,0 | 90 T | Leitung | Sukkulente, vollsonnig |
| Samt-Geldbaum (`crassula-swaziensis`) | 14 T | ×0,75 / ×2,0 | 30 T | Leitung | Sukkulente, vollsonnig, Blätter trocken halten; seit rc19 |
| Weihnachtskaktus (`holiday-cactus`) | 10 T | ×0,8 / ×1,3 | 21 T | Leitung | Knospen nicht austrocknen lassen; Kurztag für Blüte |
| Orchidee (`orchid`) | 7 T | ×0,85 / ×1,3 | 14 T | gefiltert | Rinde statt Erde, **keine Eiswürfel** |
| Schwertfarn (`boston-fern`) | 3 T | ×0,8 / ×1,4 | 30 T | gefiltert | nie austrocknen, hohe Luftfeuchte |
| Birkenfeige (`weeping-fig`) | 9 T | ×0,85 / ×1,8 | 30 T | Leitung | Blattabwurf bei Umstellen/Zugluft |
| Wachsblume (`hoya`) | 12 T | ×0,75 / ×1,8 | 30 T | Leitung | blüht leicht beengt, Blütenstand nicht entfernen |
| Usambaraveilchen (`african-violet`) | 6 T | ×0,9 / ×1,3 | 14 T | gefiltert | **von unten gießen**, Krone trocken halten |
| Schusterpalme (`cast-iron-plant`) | 14 T | ×0,8 / ×1,8 | 90 T | Leitung | extrem robust, mag keine Wurzelstörung |
| Dreimasterblume (`tradescantia`, auch **Zebrakraut**; „Zebrakraut Discolor" ist eine panaschierte Sorte derselben Art) | 5 T | ×0,8 / ×1,5 | 30 T | Leitung | einkneifen gegen Vergeilen |
| Purpurtute (`syngonium`) | 7 T | ×0,85 / ×1,6 | 30 T | Leitung | Blattform ändert sich mit dem Alter, giftig |
| Bergpalme (`parlor-palm`) | 7 T | ×0,8 / ×1,6 | 30 T | gefiltert | Spinnmilben-Vorsorge, nicht übertopfen |

Jede Art hat eigene Aliase für die Vorschläge (z.B. „Ufopflanze", „Chinese Money
Plant", „Pfannkuchenpflanze" → `pilea`; „Orchidee", „Phalaenopsis" → `orchid`).

## Erweiterung auf 100 Einträge (heute 101)

Von 25 auf **100** Arten (75 neue); der Samt-Geldbaum (*Crassula swaziensis*)
ist als **26. einzeln recherchierte Art** der **101.** Katalogeintrag (26
Stufe A + 75 Wachstumsform). Zwei Qualitätsstufen, bewusst transparent:

- **Stufe A (26 + Pflichtarten)**: eigene recherchierte Werte pro Art (siehe
  Tabellen oben und unten), mit eigenen Pflegehinweisen und Symptomen.
- **Stufe B (restliche Erweiterung)**: **Wachstumsform-Profile**. Statt für 75
  Arten Einzelwerte zu erfinden, werden konservative Gruppen-Startwerte aus der
  jeweiligen Wuchsform abgeleitet (Tabelle unten). Die Herkunft der
  Gruppenprinzipien ist belegt; alle Werte bleiben in der App vollständig
  überschreibbar. Der Code dokumentiert das in `GrowthForm::defaults()` und
  `grow()` in `catalog.rs`.

### Pflichtarten (eigens recherchiert)

| Art | Key | Besonderheit / Quelle |
|---|---|---|
| Calamondin | `calamondin` | Zitrus, Winterruhe 5–10 °C, langsame Akklimatisierung, salzempfindlich — **Texas A&M Aggie Horticulture**, **RHS** Zitrus-Guide |
| Venusfliegenfalle | `venus-flytrap` | **ausschließlich** destilliertes/Regenwasser, nie düngen, nährstoffarmes Substrat, 3–4 Monate Winterruhe — **NC State Extension**, **RHS**, **NYBG**, **Iowa State Extension** |
| Glücksfeder | `zz-plant` | bereits in Stufe A (Clemson, Brooklyn Botanic Garden) |
| Efeutute | `pothos` | bereits in Stufe A (Clemson, Penn State) |
| Sukkulenten | `echeveria`, `haworthia`, `lithops`, `kalanchoe`, `sedum`, `sempervivum`, `gasteria`, `portulacaria`, `sternwurz`, `graptopetalum` | 10 konkrete Arten + Alias „Sukkulenten"; Gruppenprinzipien nach **RHS**, **NC State**, **Wisconsin/SDSU Extension** |
| Basilikum | `basilikum` | warm, nie Blätter nass machen, Triebspitzen ernten (sonst Blüte/bitter), einjährig — **UF/IFAS**, **Wisconsin Extension** |
| Minze | `minze` | sehr durstig, wuchert über Ausläufer → eigener Topf/Wurzelsperre — **Iowa State / UF/IFAS** |
| Speisezwiebel | `speisezwiebel` | Staunässe = Zwiebel faulen; Gießen einstellen wenn Blätter umknicken, trocken lagern — **Allium/Extension-Gemüseprinzipien** |
| Bogenhanf | `sansevieria` | bereits in Stufe A |
| Begonia | `begonia` | kein Wasser auf Blätter/Rhizom, flacher Topf, Rhizom horizontal setzen — **Clemson**, **RHS**, **Missouri Extension** |
| Sternwurz | `sternwurz` + `bergaster` | **zwei Bedeutungen** aufgenommen: *Orostachys iwarenge* (sukkulente Rosette, Crassulaceae, monokarp) und historisch *Aster amellus* (Bergaster) — **DWDS**, **Mein schöner Garten**, **Wikipedia Orostachys** |

### Wachstumsform-Profile (Stufe B)

| `GrowthForm` | Basis | S/W | Düngen | Wasser | Licht | Gruppen |
|---|---|---|---|---|---|---|
| `Foliage` | 7 T | 0,85/1,7 | 30 T | Leitung | indirekt | Aglaonema, Fittonia, Caladium, Peperomia |
| `Aroid` | 7 T | 0,85/1,8 | 30 T | Leitung | indirekt | Philodendron, Dieffenbachie, Alocasia, Anthurium |
| `Succulent` | 14 T | 0,7/1,8 | 90 T | Leitung | direkt | Echeveria, Haworthia, Lithops, Sedum, Hauswurz, Sternwurz … |
| `Cactus` | 21 T | 0,5/1,5 | 90 T | Leitung | direkt | (Kakteen-Grundprofil) |
| `Carnivorous` | 3 T | 0,9/1,3 | **kein** | **destilliert** | hell | Dionaea, Nepenthes, Drosera, Sarracenia, Pinguicula |
| `Herb` | 3 T | 0,85/1,3 | 21 T | Leitung | hell | Basilikum, Minze, Petersilie, Thymian, Rosmarin … |
| `Vegetable` | 4 T | 0,8/1,4 | 14 T | Leitung | direkt | Tomate, Paprika, Gurke, Zucchini, Karotte, Salat … |
| `Bulb` | 7 T | 0,8/1,5 | 30 T | Leitung | direkt | Speisezwiebel, Knoblauch, Lauch, Schalotte |
| `Citrus` | 5 T | 0,8/1,6 | 14 T | gefiltert | direkt | Calamondin, Zitrone, Limette, Orange, Mandarine … |
| `Fern` | 3 T | 0,8/1,4 | 30 T | gefiltert | indirekt | Frauenhaarfarn, Saumfarn, Geweihfarn, Nestfarn |
| `Palm` | 7 T | 0,8/1,6 | 30 T | gefiltert | indirekt | (Palmen-Grundprofil, ergänzt Bergpalme aus Stufe A) |
| `Orchid` | 7 T | 0,85/1,3 | 14 T | gefiltert | indirekt | (Orchideen-Grundprofil, ergänzt Phalaenopsis aus Stufe A) |
| `Flowering` | 5 T | 0,9/1,3 | 14 T | gefiltert | indirekt | Begonie, Alpenveilchen, Primel, Weihnachtsstern … |
| `Woody` | 9 T | 0,85/1,8 | 30 T | Leitung | hell | Yucca, Cordyline, Schefflera, Zimmertanne, Hibiskus, Kroton |

Gruppenquellen für Gieß-/Dünge-/Licht-Grundsätze: **UF/IFAS** Caring for Houseplants, **University of Wisconsin Extension** Houseplant Care, **Iowa State Extension** Houseplant Care, **University of Maryland Extension** Houseplant Care, **Missouri Extension** G6510, **Smithsonian Gardens** Houseplant Care Sheets, **RHS** Growing Guides, **Clemson HGIC** Indoor Plants. Daraus abgeleitete Startwerte sind keine Messwerte — sie werden über `season_multiplier` (Frühling/Herbst als Mittelwert) und `Climate` (Land/Monat/Hitze) verfeinert.

**Verteilung der 101 Einträge (vor #16):** 26 Stufe A + 10 Sukkulenten + 5 Karnivoren + 8 Zitrus + 12 Kräuter + 12 Gemüse/Zwiebeln + 8 Begonien/Blühpflanzen + 5 Farne + 10 Aroiden/Blattpflanzen + 5 Gehölze = 101. Mit der Erweiterung aus #16 sind es 201 (siehe unten); `Store::migrate` verteilt neue Built-in-Arten über `catalog_version` automatisch an Bestandsdatenbanken; `speciesCatalog`/`speciesSuggest` liefern alle 201.

### Nachtrag rc19: Samt-Geldbaum und Zebrakraut

| Art | Key | Werte | Quellen / Herleitung |
|---|---|---|---|
| **Samt-Geldbaum** (*Crassula swaziensis*) | `crassula-swaziensis` | 14 T Basis, Sommer ×0,75, Winter ×2,0, 100 ml, Düngung 30 T, Leitungswasser, volle Sonne, Winterhärte `HalfHardy` (−5 °C) | **RHS** (*C. swaziensis* 'Money Maker'): Kakteenerde, volles Licht, Frühjahr–Herbst mäßig gießen ohne die Blätter zu benetzen, monatlich schwach mit ausgewogenem Flüssigdünger, im Winter sparsam, Vermehrung über Kopf-/Blattstecklinge. **SANBI PlantZAfrica**: langsam wachsend, teppichbildend, gut durchlässige Erde, Staunässe → Wurzelfäule und rostähnliche Blattflecken, verträgt Hitze und mäßigen Frost, Stecklinge/Teilung. **Succulents Network**: zwischen den Gaben durchtrocknen lassen, volle Sonne, USDA 9b–11b (≈ −3,9 °C), nicht überwässern. Härtestufe aus RHS + USDA 9b → `HalfHardy`; die abweichende Garten.org-Angabe „Zone 5a" wird als Ausreißer nicht verwendet. |
| **Zebrakraut** = Alias für *Tradescantia zebrina* (`tradescantia`) | `tradescantia` | unverändert (5 T, ×0,8 / ×1,5, 30 T) | Bestehender recherchierter Eintrag; nur die Namen/Aliase „Zebrakraut" (DE + EN) ergänzt. **Zebrakraut Discolor** ist eine panaschierte Sorte derselben Art mit derselben Pflege (**RHS**: helles, gefiltertes Licht, mäßig gießen, durchlässiges Substrat, direkte Sonne verbrennt die Blätter) → **kein** eigener Katalogeintrag, sondern Alias/Hinweis. |

## Erweiterung auf 201 Arten und Toxizität (#16)

Der Katalog wurde um **100 weitere verbreitete Zimmer-, Kübel-, Balkon- und
Gartenpflanzen** auf **201 Arten** erweitert (Stand Dezember 2026). 37 der
neuen Arten haben eigene, einzeln recherchierte Pflegehinweise in DE/EN und
FR/ES/ZH/TL (12 aus rc39 + 25 aus rc40); die übrigen 63 verwenden die
dokumentierten `GrowthForm`-Startwerte aus der Tabelle oben (Stufe B) und
sind vollständig übersetzt (EN-Name/Aliase, FR/ES/ZH/TL-Name,
Wachstumsform-Texte, Hardiness). Wo kein etablierter Trivialname belegt war,
wurde der botanische Name verwendet.

### 12 neue einzeln recherchierte Arten (DE/EN-Prosa)

| Art | Key | Besonderheit / Quelle |
|---|---|---|
| Affenmaske (*Monstera adansonii*) | `monstera-adansonii` | Kletteraroid, obere 2 cm antrocknen, hohe Luftfeuchte/Moosstab, im Winter seltener; Milchsaft giftig — **RHS**, **UF/IFAS**, **NC State Extension** (Aroiden-Prinzipien), **ASPCA** (Toxizität) |
| Birkin-Philodendron | `philodendron-birkin` | panaschierter Aroid: gutes indirektes Licht für die Streifen, obere 2–3 cm antrocknen, keine Staunässe — **RHS/UF-IFAS** Aroiden-Prinzipien, **ASPCA** |
| Zebra-Alocasia (*Alocasia zebrina*) | `alocasia-zebrina` | hell-indirekt, gleichmäßig leicht feucht, hohe Luftfeuchte, weiches Wasser, Winterruhe kühler/trockener; giftig — **RHS**, **NC State** (Alocasia), **ASPCA** |
| Medaillon-Korbmarante | `calathea-medallion` | nur destilliertes/Regenwasser (Fluorid/Salze), >60 % LF, gleichmäßig feucht, abends eingerollte Blätter normal — **RHS/UF-IFAS** Calathea-Prinzipien |
| Blauer Farn (*Phlebodium aureum*) | `phlebodium-aureum` | epiphytischer Farn, hell-indirekt, leicht feucht mit antrocknender Oberfläche, weiches Wasser — **RHS** Farn-Guide, **UF/IFAS** |
| Areca-Palme (*Dypsis lutescens*) | `dypsis-lutescens` | hell bis sonnig, hohe LF, gleichmäßig feucht, weiches Wasser, keine Staunässe — **RHS/UF-IFAS** Palmen-Guide |
| Kentia-Palme (*Howea forsteriana*) | `howea-forsteriana` | hell-indirekt, obere 3 cm antrocknen, weiches Wasser, Wedel abduschen, nicht zu tief topfen — **RHS/UF-IFAS** Palmen-Guide |
| Herzblatt-Hoya (*Hoya kerrii*) | `hoya-kerrii` | sukkulente Epiphyten-Hoya: zwischen den Gaben fast durchtrocknen, hell mit Morgen-/Abendsonne, sehr sparsam im Winter — **RHS/UF-IFAS** Hoya-Prinzipien, **ASPCA** (ungiftig) |
| Wassermelonen-Peperomie (*Peperomia argyreia*) | `peperomia-argyreia` | hell-indirekt, obere 1–2 cm antrocknen, kleine Töpfe/flache Wurzeln, keine Staunässe, Blätter nicht von oben benetzen — **RHS/UF-IFAS** Peperomia-Prinzipien |
| Zylindrischer Bogenhanf (*Dracaena angolensis*) | `sansevieria-cylindrica` | wie Bogenhanf: komplett durchtrocknen, sehr hell bis sonnig, weiches/destilliertes Wasser, sparsam düngen — **Clemson/UF-IFAS** Sansevieria, **ASPCA** |
| Rutenkaktus (*Rhipsalis baccifera*) | `rhipsalis-baccifera` | epiphytischer Kaktus: gleichmäßig leicht feucht statt knochentrocken, hell-indirekt, weiches Wasser — **RHS/NC State** Epiphyten-Kakteen |
| Lorbeerfeige (*Ficus microcarpa*) | `ficus-microcarpa` | hell bis hell-indirekt, obere 2–3 cm antrocknen, schnittverträglich, kein Zugluft; Milchsaft reizt/giftig — **RHS/UF-IFAS** Ficus, **ASPCA** |

### 25 weitere beliebte Arten einzeln recherchiert (rc40)

Diese 25 Arten haben jetzt eigene DE/EN-Pflegehinweise und Symptome sowie
eigene FR/ES/ZH/TL-Texte in `species_*.rs`; ihre Werte weichen bewusst von
den Wachstumsform-Defaults ab, wo die Art es verlangt. Quellen je Gruppe:
**RHS Growing Guides**, **UF/IFAS Extension**, **NC State Extension**,
**Clemson HGIC**, **Missouri Botanical Garden**, **ASPCA Toxic and Non-Toxic
Plants** (Toxizität) und **VPIS Pet Safe Plants**.

| Art | Key | Werte (Basis, S/W, ml, Düngen, Wasser, Licht) | Besonderheit / Quelle |
|---|---|---|---|
| Samt-Philodendron (kriechend) | `philodendron-gloriosum` | 8 T, ×0,9/1,7, 250 ml, 30 T, Leitung, indirekt | kriechendes Rhizom, breiter flacher Topf, nicht vergraben — RHS/UF-IFAS Aroiden, ASPCA |
| Samt-Philodendron (kletternd) | `philodendron-micans` | 8 T, ×0,85/1,9, 220 ml, 30 T, Leitung, indirekt | obere 2–3 cm trocknen, Blätter nicht nass wischen — RHS/UF-IFAS, ASPCA |
| Schwarzsamt-Alocasia | `alocasia-black-velvet` | 7 T, ×0,9/2,0, 150 ml, 30 T, gefiltert, indirekt | Juwel-Alocasia, sehr luftige Erde, kühle Trockenruhe — RHS/NC State Alocasia, ASPCA |
| Samtanthurium | `anthurium-clarinervium` | 7 T, ×0,9/1,8, 180 ml, 30 T, gefiltert, indirekt | Epiphyt, Rinde/Perlite, >60 % LF — RHS/UF-IFAS Anthurium, ASPCA |
| Silber-Pothos | `scindapsus-pictus` | 8 T, ×0,85/1,9, 200 ml, 30 T, Leitung, indirekt | kletternd/hängend, normale Luftfeuchte, Winter trockener — RHS/UF-IFAS, ASPCA |
| Mini-Monstera | `rhaphidophora-tetrasperma` | 7 T, ×0,9/1,8, 250 ml, 21 T, Leitung, indirekt | Moosstab, gute Lichtmenge für Einschnitte — RHS/UF-IFAS Aroiden, ASPCA |
| Gefiedertes Fensterblatt | `epipremnum-pinnatum` | 7 T, ×0,85/1,8, 250 ml, 30 T, Leitung, indirekt | Kletterhilfe, größere Blätter bei gutem Licht — RHS/UF-IFAS, ASPCA |
| Lanzen-Korbmarante | `calathea-lancifolia` | 6 T, ×0,8/1,5, 200 ml, 30 T, destilliert, indirekt | nur destilliert/Regenwasser, >60 % LF — RHS/UF-IFAS Calathea |
| Zebra-Korbmarante | `calathea-zebrina` | 6 T, ×0,8/1,5, 220 ml, 30 T, destilliert, indirekt | weiches Wasser, abends eingerollt normal — RHS/UF-IFAS Calathea |
| Dreifarbige Stromanthe | `stromanthe-triostar` | 6 T, ×0,8/1,5, 200 ml, 30 T, destilliert, indirekt | hell für rosa Unterseiten, hohe LF — RHS/UF-IFAS Marantaceae |
| Duft-Drachenbaum | `dracaena-fragrans` | 10 T, ×0,85/1,9, 300 ml, 30 T, destilliert, indirekt | fluoridempfindlich, obere 4–5 cm trocknen — RHS/UF-IFAS Dracaena |
| Silber-Kolbenfaden | `aglaonema-silver-bay` | 9 T, ×0,85/1,8, 220 ml, 30 T, gefiltert, indirekt | toleriert Halbschatten, weiches Wasser — RHS/UF-IFAS Aglaonema, ASPCA |
| Buntnessel | `coleus` | 4 T, ×0,85/1,7, 180 ml, 14 T, Leitung, hell | Triebspitzen/Blüten entfernen, gleichmäßig feucht — UF/IFAS/NC State, ASPCA |
| Tupfenblatt | `hypoestes-phyllostachya` | 4 T, ×0,85/1,5, 150 ml, 30 T, Leitung, hell | regelmäßig einkneifen, sonst vergeilt — UF/IFAS/NC State, VPIS |
| Leuchterblume | `ceropegia-woodii` | 14 T, ×0,82/1,9, 100 ml, 90 T, Leitung, hell | sukkulent, komplett abtrocknen, flacher Topf — RHS/NC State, VPIS |
| Erbsenpflanze | `curio-rowleyanus` | 16 T, ×0,8/1,9, 100 ml, 90 T, Leitung, hell | Blätter speichern Wasser, nicht dauerhaft nass — RHS/NC State, ASPCA |
| Luftpflanze | `tillandsia` | 3 T, ×0,8/1,5, 80 ml, 60 T, gefiltert, hell | wöchentlich 20–30 min tauchen, kopfüber abtropfen, keine Erde — UF/IFAS Bromelien |
| Dendrobium-Orchidee | `dendrobium-nobile` | 7 T, ×0,85/1,4, 150 ml, 14 T, gefiltert, hell | Rinde, kühle trockene Winterruhe für Blüten — RHS/AOS-Dendrobium |
| Gardenie | `gardenia-jasminoides` | 4 T, ×0,85/1,4, 250 ml, 21 T, gefiltert, hell | sauer, kalkempfindlich, kühle Nächte — RHS/UF-IFAS, ASPCA |
| Kamelie | `camellia-japonica` | 5 T, ×0,85/1,4, 300 ml, 30 T, gefiltert, hell | sauer, kühle Winterruhe 5–12 °C — RHS/Missouri Botanical Garden, ASPCA |
| Bougainvillea | `bougainvillea` | 5 T, ×0,8/1,8, 350 ml, 21 T, Leitung, direkt | volle Sonne, Trockenheit fördert Blüte — RHS/UF-IFAS, VPIS |
| Fuchsie | `fuchsia` | 4 T, ×0,85/1,5, 200 ml, 14 T, Leitung, hell | kühler Halbschatten, Knospenabfall bei Hitze — RHS/UF-IFAS, VPIS |
| Clivia | `clivia` | 7 T, ×0,85/1,6, 250 ml, 30 T, Leitung, indirekt | kühle trockene Winterruhe, blüht in engen Töpfen — RHS/NC State, ASPCA |
| Zimmerazalee | `azalea` | 4 T, ×0,85/1,4, 200 ml, 21 T, gefiltert, hell | sauer, kalkempfindlich, nie ganz austrocknen — RHS/UF-IFAS, ASPCA |
| Kaninchenohr-Kaktus | `opuntia-microdasys` | 21 T, ×0,6/1,6, 100 ml, 90 T, Leitung, direkt | komplett abtrocknen, Glochiden nicht berühren — RHS/NC State Kakteenguide |

### 63 verbleibende Wachstumsform-Arten (Stufe B)

- **Aroiden (3):** `anthurium-crystallinum`, `zantedeschia-aethiopica`,
  `colocasia-esculenta`
- **Blattschmuck/Calathea (6):** `ctenanthe-burle-marxii`,
  `dracaena-reflexa`, `dracaena-sanderiana`, `dieffenbachia-amoena`,
  `homalomena-rubescens`, `pilea-cadierei`
- **Farne (7):** `pellaea-rotundifolia`, `polypodium-vulgare`,
  `asplenium-bulbiferum`, `cyrtomium-falcatum`, `blechnum-gibbum`,
  `microsorum-diversifolium`, `didymochlaena-truncatula`
- **Palmen (8):** `chamaerops-humilis`, `trachycarpus-fortunei`,
  `washingtonia-filifera`, `phoenix-canariensis`, `livistona-chinensis`,
  `rhapis-excelsa`, `butia-capitata`, `syagrus-romanzoffiana`
- **Orchideen (5):** `cymbidium`, `oncidium`, `cattleya`, `vanda`,
  `zygopetalum`
- **Bromelien (5):** `guzmania`, `aechmea`, `neoregelia`, `vriesea`,
  `cryptanthus`
- **Sukkulenten/Kakteen (12):** `aeonium`, `pachyphytum-oviferum`,
  `cotyledon-orbiculata`, `dischidia-ruscifolia`, `euphorbia-milii`,
  `euphorbia-trigona`, `hylocereus-undatus`, `mammillaria-elongata`,
  `echinopsis-chamaecereus`, `aloe-juvenna`, `sedum-adolphi`,
  `echeveria-pulvinata`
- **Gehölze/Blühpflanzen (9):** `jasminum-sambac`, `dipladenia`,
  `pelargonium`, `petunia`, `hydrangea`, `sinningia`, `rosa`, `oleander`,
  `schefflera-actinophylla`
- **Kräuter/Garten (8):** `lavendel`, `echinacea-purpurea`, `calendula`,
  `aloysia-citrodora`, `cymbopogon-citratus`, `fragaria`, `olea-europaea`,
  `laurus-nobilis`

Zusammen mit den 12 einzeln recherchierten Arten aus rc39 und den 25 aus rc40
sind das die 100 neuen Einträge (37 mit eigener Prosa, 63 mit
Wachstumsform-Profil).

- **FR/ES/ZH/TL-Übersetzungen (aufbauend):** Die 37 neu recherchierten Arten
  haben auch in `species_{fr,es,zh,tl}.rs` eigene kurze Pflegehinweise und
  Symptomtexte; die übrigen 63 nutzen die übersetzten Wachstumsform-Texte.
  Für alle 100 neuen Arten wurden außerdem der EN-Katalog, die FR/ES/ZH/TL-Namen,
  die Wachstumsform-Zuordnung und die Winterhärte-Zeile ergänzt. Die
Hardiness-Bänder folgen wie bisher RHS/USDA (tropische Zimmerpflanzen
`Tender`, Kübel-/Mittelmeerarten `HalfHardy`, winterharte Gartenarten
`Hardy`/`VeryHardy`).

### Toxizität für Haustiere und Kinder

Jedes der 201 Profile trägt ein `Toxicity`-Feld:

- `non_toxic` – laut ASPCA-Liste ungiftig für Hunde/Katzen (bzw. in der
  VPIS-Liste als haustiersicher geführt); trotzdem kein Futter.
- `mildly_toxic` – giftig/reizend mit meist leichten Magen-Darm-/Haut-
  symptomen (z. B. Ficus/Milchsaft, Dracaena, Sansevieria, Aloe, Jadebaum,
  Zitrusblätter/-schalen).
- `toxic` – bekanntermaßen giftig für Haustiere und/oder Kinder (z. B.
  Calciumoxalat-Raphiden der Araceae wie Monstera, Philodendron,
  Dieffenbachie, Alocasia, Caladium, Syngonium; Kalanchoe; Oleander;
  Azalee/Rhododendron; Hortensie; Amaryllis/Clivia; Euphorbia-Arten;
  Allium-Arten; Nachtschatten-Grün).

Quellen (abgerufen Dezember 2026):
**ASPCA Toxic and Non-Toxic Plants** (`aspca.org/pet-care/animal-poison-control/toxic-and-non-toxic-plants`)
für die Einzelarten; ergänzend **Veterinary Poisons Information Service
(VPIS) Pet Safe Plants** für als haustiersicher gelistete Arten sowie
**Poison Control** für *Strelitzia*/*Birds of Paradise*. Die Einstufung ist
eine Orientierung, kein medizinischer Rat; die App zeigt Label, kurze
Einordnung und den Hinweis, bei Symptomen Tierarzt/Arzt zu kontaktieren.
Die Pflegewerte der 100 neuen Arten sind entweder oben einzeln belegt oder
aus den dokumentierten Wachstumsform-Profilen abgeleitet; alle Werte bleiben
in der App überschreibbar.

## Umtopfen

Wunschgemäß **kein eigenes Erinnerungs-Feature**: Umtopfen steckt als
`Umtopfen: …`-Hinweis in den `care_notes` jeder Art und ist damit Teil der
vorausgefüllten (und editierbaren) Pflegehinweise. Typische Angaben: Intervall
(1–5 Jahre je nach Art), Jahreszeit (Frühjahr), Topfgröße, Substrat und
Besonderheiten (z.B. „nach dem Umtopfen 5–6 Wochen nicht düngen" bei Hoya,
„eine Woche trocken halten" bei Kakteen, „Krone über der Erde lassen" beim
Usambaraveilchen).

## Vorausgefüllte Pflegehinweise

Pro Art sind hinterlegt (in `care_notes` / `health_signs`):

- **Gießverhalten**: wie trocken die Erde sein muss, Staunässe vermeiden,
  Untersetzer leeren
- **Wasserqualität**: „nur destilliertes Wasser" für Bogenhanf, Grünlilie,
  Einblatt (Fluorid/Chlor); Leitungswasser für die übrigen
- **Licht & Temperatur**, Winterruhe, Blattpflege, Tierverträglichkeit
- **Woran erkenne ich, wie es der Pflanze geht?** z.B. Monstera: hängende/
  eingerollte Blätter = Durst, gelbe untere Blätter bei nasser Erde = zu viel
  Wasser, braune Spitzen = trockene Luft/Salze, Blätter ohne Schlitze = zu
  wenig Licht. Einblatt: deutliches Hängen = akuter Durst. Bogenhanf: weiche,
  umknickende Blätter = Wurzelfäule.

## Topf, Substrat, Drainage und Gießmenge (#17)

Die Empfehlung ist eine transparente **Orientierung**, keine Messung. Der
Kern (`crates/water-me-core/src/watering.rs`) startet mit der recherchierten
Art-Standardmenge `amount_ml` für einen Referenztopf von ca. **2 Litern**
(≈ 14 cm Durchmesser × 13 cm Höhe). Sind Durchmesser und Höhe angegeben, wird
das Zylindervolumen `π · (d/2)² · h` geschätzt und die Menge linear skaliert,
begrenzt auf den Faktor 0,4–2,5 und auf 25 ml gerundet. Ohne Topfdaten bleibt
die Art-Menge unverändert (Altbestand funktioniert ohne Angaben).

Quellen für die Einordnung: **RHS** (Container watering: Wasser langsam und
gründlich geben, Menge hängt von Topfvolumen und Substrat ab; ~10 % des
Topfvolumens als Anhalt, Ton trocknet schneller als Kunststoff), **Clemson
HGIC** (Indoor Plants – Watering: poröse Tonpötte trocknen schneller, torf-
haltige Mischungen halten mehr Wasser, durchdringend gießen bis Wasser unten
austritt), **Iowa State / Missouri Extension** und **Virginia Tech VCE**
(Topf mit Abzugsloch, Überschuss nach 10–20 Minuten entfernen, torfhaltige
Erde kann beim Austrocknen wasserabweisend werden, mineralische/barkhaltige
Mischungen drainieren schneller; unten gießen bei blattempfindlichen Arten).

Abgeleitete Hinweise:
- **Ton** → trocknet schneller, häufiger kontrollieren; **Kunststoff** →
  speichert Feuchtigkeit länger, Staunässe prüfen.
- **Torfhaltig** → hält viel Wasser, langsam mehrmals gießen, wenn trocken;
  **mineralisch** → drainiert schnell; **Kakteensubstrat** → nur gießen wenn
  völlig trocken, danach komplett abtrocknen; **Orchideenrinde** → gründlich
  durchspülen/abtropfen.
- **Keine Drainage** → hohes Staunässe-Risiko, vorsichtig gießen, langfristig
  Topf mit Abzugsloch; unangekündigte Drainage → mittleres Risiko/Hinweis.
- **Von unten gießen** bei blattempfindlichen Arten (`african-violet`,
  `calathea`, `maranta`, `begonia`, `knollenbegonie`, `alpenveilchen`,
  `streptocarpus`) gemäß Extension-Empfehlung, Blätter trocken zu halten.
- Kein automatisches Ändern des Gießintervalls: Topfmaterial/Substrat
  beeinflussen die Häufigkeit, die App bleibt bei der dokumentierten
  Klima-/Saisonformel; die Menge bleibt überschreibbar.

## Lichtmessung (#18)

Reine Android-Funktion (`LightMeterDialog.kt`), der Rust-Kern bleibt
unverändert. Die App liest den Umgebungslichtsensor (`Sensor.TYPE_LIGHT`) über
`SensorManager`; dafür ist **keine** Manifest-Berechtigung nötig (insbesondere
kein `CAMERA`), und die Messwerte verlassen das Gerät nicht. Der Sensor wird
rollierend über ca. 3 Sekunden gemittelt, um Wackler und Schatten zu glätten.
Die Kategorien sind eine bewusste **grobe Orientierung**, keine kalibrierte
Messung (Telefon-Sensor statt Blattoberfläche, Herstellerabweichungen):

| Kategorie | Lux-Bereich (grob) | App-Lichtstufe |
|---|---|---|
| Schatten | `< 250 lx` | `low` |
| Indirekt hell | `250–1.500 lx` | `indirect` |
| Hell / Halbschatten | `1.500–10.000 lx` | `bright` |
| Direkte Sonne | `≥ 10.000 lx` | `direct` |

Die Bereiche orientieren sich an den üblichen Lichtklassen der
Zimmerpflanzen-Literatur (**RHS** „Light levels for houseplants“, **UF/IFAS**
Houseplant Care, **Clemson HGIC** Indoor Plants) und sind für die App bewusst
grob zusammengefasst. Der Vergleich mit dem Pflanzenbedarf ist tolerant:
Pflanzen mit `low` dürfen auch `indirect` bekommen, `indirect`-Pflanzen auch
`bright`; niedrigere Messung meldet „zu dunkel“, höhere „zu viel direktes
Licht“. Der Messwert kann in Anlegen/Bearbeiten/Detail direkt als Lichtstufe
übernommen werden.

## Symptom-Ratgeber (#14)

Der Ratgeber in `crates/water-me-core/src/symptom/` ist eine kuratierte
Offline-Hilfe für 16 häufige Probleme: gelbe Blätter, braune Blattspitzen,
Welke, Wurzelfäule/Staunässe, Spinnmilben, Trauermücken, Wollläuse,
Schildläuse, Thripse, Blattläuse, Sonnenbrand, Überdüngung, Nährstoffmangel,
lange dünne Triebe, Blattabfall und Knospenabfall. Je Eintrag sind
Erkennungsmerkmale, wahrscheinliche Ursachen, Sofortmaßnahmen und Vorbeugung
hinterlegt; ein Disclaimer macht klar, dass es Anhaltspunkte und keine
Ferndiagnose sind.

**Quellen** (dieselben hortikulturellen Beratungsstellen wie oben, keine
Foren): **RHS** „Leaf damage on houseplants" (`rhs.org.uk`), **Penn State
Extension** „Pest and Disease Problems of Indoor Plants"
(`extension.psu.edu`), **University of Minnesota Extension** „Managing insects
on indoor plants" (`extension.umn.edu`) und **UF/IFAS Gardening Solutions**
„Integrated Pest Management" sowie die Hauspflanzen-Profile
(`gardeningsolutions.ifas.ufl.edu`); die Standort-, Gieß- und Düngethemen
stützen sich auf die bereits für die Pflegeprofile ausgewerteten Quellen.

**Bewusst qualitativ:** Der Ratgeber führt keine neuen Zahlenwerte
(Gießintervalle, Dosierungen, Temperaturen) ein und keine Pflegeformel ein;
er beschreibt Merkmale und Maßnahmen in Worten und verweist bei starkem oder
unklarem Befall an Gärtnerei/Fachstelle. Die Texte sind auf Deutsch kanonisch
(`de.rs`) und in EN (`en.rs`), FR (`fr.rs`), ES (`es.rs`), ZH (`zh.rs`) und TL
(`tl.rs`) übersetzt; UI-only-Sprachen nutzen die englischen Texte. Tests in
`symptom/mod.rs` prüfen 14–20 vollständige Einträge in allen sechs vollen
Sprachen; `tests/display_text.rs` prüft die deutschen Texte auf korrekte
Umlaute/ß.

## Land + Monat (Klima-Modell)

Ohne GPS und ohne Wetter-API (die App bleibt lokal und ohne Konto):

1. **Land** = ISO-3166-Code aus der Geräte-Locale (`Locale.getDefault().country`),
   per `configureClimate` in den Settings hinterlegt. Kein Standort-Recht nötig.
2. **Hemisphäre** aus einer eingebauten Länderliste: auf der Südhalbkugel
   (AU, NZ, ZA, AR, BR, CL …) sind die Jahreszeiten um 6 Monate verschoben —
   Januar ist dort Sommer, nicht Winter.
3. **Klimaband** `temperate` / `tropical` / `arid` steuert die Amplitude des
   Hitze-Effekts (Tropen: fast konstant, arid: stärker).
4. **Monat** (Systemzeit, 1–12) bestimmt Saison *und* einen Hitze-Index.
   Heiß → kürzeres Intervall („häufiger gießen"), Formel:
   `Intervall = Basis × Saisonfaktor × (1 − Amplitude × Hitzeindex)`,
   minimum 1 Tag.

`Store::due()` verwendet dieselbe Klima-Logik, damit die Fälligkeit übers Jahr
konsistent bleibt. `speciesCatalog(country, month)` liefert die konkrete
Empfehlung (`recommended_interval_days`) plus `spring_days` / `summer_days` /
`autumn_days` / `winter_days` für die UI.

### Standort: drinnen, saisonal draußen, ganzjährig draußen

Das Land allein beschreibt den Standort einer Pflanze nicht. Eine Monstera auf
dem Balkon in Sizilien lebt anders als dieselbe Monstera im Zimmer in
Helsinki. Deshalb hat **jede Pflanze** ein Feld `location`
(`PlantLocation::Indoor` / `OutdoorSeasonal` / `OutdoorYearRound`), ein
eigenes `air_conditioned`, ein `heated_in_winter` und ihr vorhandenes `light`
(`LightLevel`); das frühere globale `Settings.air_conditioned` ist seit
Schema v3 nur noch ein totes Altfeld (Migration kopiert den Wert einmal auf die
bestehenden Pflanzen, damit Backups lesbar bleiben).

**Drinnen** (`Indoor`) gilt ein eigener Temperaturrahmen: Wohnräume liegen
üblicherweise bei **19–26 °C**, unabhängig vom Land und von der Jahreszeit.
Das Klimaband des Landes wird deshalb für den Hitze-Term ignoriert
(`Climate::for_plant`), es bleiben nur die lichtgetriebenen Saisonfaktoren.
Ein *klimatisiertes* Zimmer (`air_conditioned = true`) setzt
`heat_amplitude_at(month) = 0.0` — im Sommer wird es nicht wärmer, es ändern
sich nur die Lichtverhältnisse. Der Hitze-Term entfällt
(`heat_factor = 1.0`), das Intervall ergibt sich allein aus
`Basis × Saisonfaktor`. Das 4-Jahreszeiten-Profil bleibt voll wirksam.

**Draußen** (`OutdoorSeasonal`, `OutdoorYearRound`) kommt das echte Wetter ins
Spiel. Gegenüber dem alten Zimmer-Modell sind drei Dinge anders:

| Standort | Hitze-Amplitude | Saisonfaktoren |
|---|---|---|
| `Indoor` | `0.15` (A/C: `0.0`) | Katalogprofil, im Winter bei Heizung ×0,85 |
| `OutdoorSeasonal` | in der warmen Jahreszeit `0.30`/`0.35`, im Winter der **Indoor**-Wert | Sommer ×0,85 · Frühjahr/Herbst ×0,95 · Winter = Innenprofil |
| `OutdoorYearRound` | wie `OutdoorSeasonal`, aber auch im Winter draußen | wie `OutdoorSeasonal`, Winter zusätzlich ×2,20 (Winterruhe) |

Die Faktoren bilden ab, was draußen wirklich passiert: intensive Sonne und Wind
trocknen einen Topf im Sommer deutlich schneller aus (×0,85 = häufiger gießen),
und die **Winterruhe** verlangt bei ganzjährig draußen stehenden Pflanzen ein
Vielfaches des Zimmer-Intervalls (×2,20), weil die Pflanze bei Kälte kaum
transpiriert. Dazu kommt der **Lichtfaktor** für die Jahreszeiten, die die
Pflanze wirklich draußen steht (siehe unten). Alle Werte werden auf
`0.2 … 6.0` geklemmt. Die Faktoren stehen als `seasonal_factors` **in der
Pflanze** (nicht im Katalog), damit `Store::refresh_schedules` sie beim
Monats-/Landeswechsel unverändert weiterverwenden kann; ein Standort-, Licht-
oder Heizungswechsel schreibt sie über `catalog::seasonal_factors_for` neu.

**Licht** (`Plant.light`, dieselbe `LightLevel` wie im Artprofil — kein zweites
Feld „Außenlicht“): Drinnen ist der Wert reine Pflegeinformation, draußen
entscheidet er mit, wie schnell der Topf austrocknet. Volle Sonne erwärmt Topf
und Blätter stärker und verdunstet mehr Wasser als Schatten; die Faktoren
gelten nur, solange die Pflanze tatsächlich draußen steht (`PlantClimate::
is_outdoors_in`, bei `OutdoorSeasonal` also nicht im Winter):

| `light` | Faktor draußen |
|---|---|
| `direct` (volle Sonne) | ×0,90 |
| `bright` (Halbschatten) | ×1,00 |
| `indirect` (hell, ohne Sonne) | ×1,10 |
| `low` (Schatten) | ×1,20 |

Beim Anlegen füllt die Art den Wert vor (`care.light`), der Nutzer kann ihn im
Dialog jederzeit überschreiben. Die Faktoren sind wie die übrigen eine
dokumentierte Faustregel (Verdunstungskraft ~ Dampfdruckdefizit, das mit
Sonneneinstrahlung und Blatttemperatur steigt; vgl. RHS/Gartenbau-Extension-
Hinweise „full sun dries out faster") und keine Messwerte.

**Im Winter geheizt** (`Plant.heated_in_winter`): In Europa ist im Winter die
**Heizung** der größere Effekt auf die Verdunstung, nicht die Klimaanlage.
Beheizte Räume haben im Winter relative Luftfeuchten um 30–40 % statt ~50 %;
die trockenere Luft vergrößert das Dampfdruckdefizit, der Topf trocknet
schneller aus. Ein eigener Haken erfasst das, weil A/C (Sommer, Temperatur)
und Heizung (Winter, Luftfeuchte) verschiedene Jahreszeiten betreffen:

- gilt für `Indoor` und `OutdoorSeasonal` (die im Winter drinnen steht),
- **nie** für `OutdoorYearRound` (bleibt draußen; Normalisierung in
  `PlantClimate::from_plant` und im Store),
- wirkt nur auf den Winterfaktor (×0,85 = kürzeres Intervall), nicht auf
  Sommer oder Übergangszeiten — die Heizperiode ist in der App der Winter.

`heat_amplitude_at` rechnet den Standort **pro Monat** aus: `OutdoorSeasonal`
verwendet in seiner kalten Jahreszeit (Nordhalbkugel Oktober–März, Südhalbkugel
umgekehrt) den Indoor-Wert, weil die Pflanze dann drinnen steht. Damit bleibt
das Intervall über den Winter konsistent, ohne dass der Nutzer zweimal im Jahr
etwas umstellen muss.

`Store::set_plant_profile` (FFI: `configure_plant_location`,
`configure_plant_air_conditioning`, `configure_plant_heating`,
`configure_plant_light`) schreibt Profil, Saisonfaktoren und `interval_days` in
einem Schritt und ruft `Plant::touch()`. `Store::due()` / `plant_schedule()` /
`stats()` lesen das Klima über `Store::climate_for(&plant, now)` immer live,
`updated_at` bleibt bei `refresh_schedules` unangetastet (kein Sync-Churn).
`refresh_schedules` läuft bei App-Start und in `onResume()` (Monatswechsel).
Die Auswahl des **Landes** erfolgt in der App über eine Liste (kein Freitext),
da das Land Hemisphäre und Klimaband festlegt; auch sie wird nach dem Schließen
sofort in der Liste wirksam. Schema v4 füllt bei der Migration einmalig
`light` aus der Art (vorher gab es keinen UI-Weg, es zu setzen) und berechnet
das gespeicherte Saisonprofil neu; `heated_in_winter` startet für alle
bestehenden Pflanzen als `false`.

### Winterhärte und Frost-Warnungen

Ob eine Art ganzjährig draußen überlebt, hängt von ihrer Winterhärte ab.
`catalog/hardiness.rs` ordnet **allen 201 Arten** ein Band zu (untere Grenze
der überstandenen Tiefsttemperatur):

| Band | untere Grenze | typische Vertreter (echte Tabelleneinträge) |
|---|---|---|
| `Tender` | **+2 °C** | Monstera, Gummibaum, Pothos, Calathea, Orchidee, Basilikum, Tomate, Gurke |
| `HalfHardy` | **−5 °C** | Bogenhanf, Grünlilie, Kakteen, Glücksfeder (ZZ), Samt-Geldbaum, Citrus, Yucca, Cordyline, Hibiskus |
| `FrostHardy` | **−10 °C** | Aloe, Schusterpalme (Aspidistra), Rosmarin |
| `Hardy` | **−15 °C** | Dill, Thymian, Salbei, Speisezwiebel, Lauch, Karotte, Sternwurz |
| `VeryHardy` | **−30 °C** | Minze, Petersilie, Schnittlauch, Oregano, Knoblauch, Sempervivum, Primel |

Gemüse und Kräuter liegen bewusst bei den Bändern ihrer **Freilandkultur**,
nicht bei „Zimmerpflanze": eine Tomate im Topf auf dem Balkon erfriert bei
+2 °C, Petersilie übersteht den Winter. Die Zuordnung folgt der
**RHS-Härteskala** (H1–H7, „hardy in most of the UK") und den veröffentlichten
**USDA-Zonen** der Artbeschreibungen; sie ist bewusst konservativ, weil
Topfpflanzen früher frieren als ausgepflanzte. `VeryHardy` liegt bei −30 °C,
damit Minze in Finnland (Zone 5 ≈ −29 °C) nicht fälschlich gewarnt wird.

Dazu kommt ein **Länderband**: `COUNTRY_ZONES` ordnet 42 Länder einer
typischen Mindesttemperatur zu (DE/AT/CH ≈ −17 °C, ES ≈ −5 °C, SE/FI ≈ −25 °C,
PH/SG ≈ +15 °C …). Für Länder mit extrem großer Klima-Spreizung — **US, CA,
AU, CN, RU** — ist ein einzelner Wert sinnlos: dort fragt die App einmalig die
**USDA-Zone** (3–12) ab (`Settings.usda_zone`, `configure_usda_zone`) und
rechnet sie über `zone_min_temp_c()` in eine Mindesttemperatur um. Die App
zeigt dafür einen kurzen Hinweis mit Verweis auf die USDA-Karte
(planthardiness.ars.usda.gov) — ohne Zone warnt sie nicht, statt zu raten.

`warnings::outdoor_warning` liefert für **ganzjährig draußen** stehende
Pflanzen drei Arten von Hinweisen:

- `FrostRisk` — Art-Grenze liegt über der Länder-/Zonen-Mindesttemperatur.
- `JuvenileRisk` — die Art ist nur als ausgewachsene Pflanze winterhart
  (`JUVENILE_SENSITIVE`, Jungpflanzen-Aufschlag **+4 °C**, Alter < **2 Jahre**
  aus `Plant.acquired_on`).
- `ZoneMissing` — Land braucht eine Zone, es ist keine gesetzt.

Die Hinweise sind **Hinweise, keine Sperren**: `plant_add`,
`configure_plant_location` und `plant_warnings` geben sie zurück, die App zeigt
sie einmal pro Sitzung in einem Dialog mit „Trotzdem draußen lassen". Der
Hinweis erinnert zusätzlich daran, dass ein Topf schneller friert als das Beet
und eine Hauswand schützt. `FrostRisk`/`JuvenileRisk` tragen die Zahlen der Art
und des Landes mit, damit die UI keine Klimaformel nachbaut. **Wechselt der
Nutzer das Land oder die USDA-Zone**, gilt die frühere Bestätigung nicht mehr:
die App merkt sich den Klimawechsel (`climateEpoch`) und zeigt den Dialog für
die bestehenden Außenpflanzen erneut, die CLI gibt die neuen Hinweise direkt
nach `water-me climate …` aus. Sonst würden Pflanzen nach einem Umzug
stillschweigend mit einem veralteten Urteil weiterlaufen.

### Anfangsdaten, Düngung und Fälligkeit

Beim Anlegen lassen sich **„Zuletzt gegossen"** und **„Zuletzt gedüngt"**
als Datum angeben. Beide erzeugen je ein append-only `WateringEvent` an diesem
Tag, damit die Pflanze sofort im richtigen Zyklus startet statt als sofort
fällig zu gelten. Wichtig: `Store::last_watered()` schließt Events mit
`fertilized = true` aus — Düngen ist kein Gießen und darf den Gießzyklus nicht
zurücksetzen. `Store::last_fertilized()` wertet genau diese Events aus.

`plant_schedule()` berechnet für jede aktive Pflanze `due_at` (aus letztem
Gießen + aktuellem Klima-Intervall), `days_overdue`,
`last_watered_at` / `last_fertilized_at` zur Vorbefüllung des
Bearbeiten-Dialogs sowie `fertilizer_due_soon`. Die UI markiert überfällige
Pflanzen damit **rot** und bietet Sofortfunktionen zum **Suchen** (Name,
Zimmer, Art), Filtern nach **Zimmer** oder **nur fällige Pflanzen** (gleiche
`due()`-Menge wie der Kopfzeilen-Zähler) sowie zum Sortieren nach **nächster
Fälligkeit** bzw. **kürzestem / längstem Gießintervall**. Die Kopfzeile der
Liste bleibt dabei minimalistisch: eine **Lupe** klappt das Suchfeld aus, im
Filter-Chip steht nur der **aktuelle** Filter (Tippen klappt die verfügbaren
aus), und die Sortierung ist ein reiner **Pfeil** (`↕` / `↑` / `↓`) mit
aufklappbarer Optionsliste — ein zweites Antippen derselben Option kehrt die
Reihenfolge um.

Fällige Pflanzen zeigen neben „Gießen" einen **Snooze-Button** (`⏰`), weil die
Erde manchmal noch feuchter ist als gedacht: er verschiebt die Fälligkeit um
**1–10 Tage** (`Store::SNOOZE_MIN_DAYS`/`SNOOZE_MAX_DAYS`, `plant_snooze`).
Das ist ausdrücklich **kein** Gießen — es entsteht kein `WateringEvent`,
`last_watered_at` bleibt unverändert, und `due_at` ist der spätere der beiden
Termine (Gießintervall vs. `Plant.snoozed_until`). Echtes Gießen löscht den
Snooze und startet den Zyklus normal neu; `refresh_schedules` lässt ihn
unangetastet, damit ein Monats-/Landeswechsel die Verschiebung nicht aufhebt.

Der frühere eigene **Düngen**-Button ist in der **Spezialpflege** aufgegangen
(siehe nächster Abschnitt). Die Düngen-Aufgabe erscheint nur, wenn ein
`fertilizer_interval_days` hinterlegt ist **und** die nächste Düngung höchstens
`Store::FERTILIZER_LEAD_DAYS` (3 Tage) entfernt bzw. bereits überfällig ist —
Düngen kommt selten vor, deshalb bleibt die Aktion im restlichen Zyklus
ausgeblendet. Der `Spezialpflege`-Zähler der Kopfzeile zählt genau die
Pflanzen mit mindestens einer fälligen Aufgabe. Wird **früher** gedüngt, trägt
man das Datum im Bearbeiten-Dialog nach (append-only Event), wodurch sich der
Zyklus und damit auch das Fenster neu berechnen.

### Special Care (Aufgaben außer Gießen)

Statt eines eigenen Düngen-Buttons bündelt ein brauner
**Spezialpflege**-Button alle nicht-wässernden Aufgaben: Düngen,
Blätter abwischen (`leaf_cleaning`), Besprühen (`misting`), Drehen
(`rotating`), Rückschnitt (`pruning`), Schädlingskontrolle (`pest_control`),
Umtopfen (`repotting`) und frei definierbare eigene Aufgaben (`custom`). Jede Pflanze besitzt ihre
Aufgaben in `Plant.special_care_tasks` (Id, Art, Name, Anleitung, Intervall,
Saisonfaktoren, aktiv/inaktiv, task-eigenes Snooze-Datum). Erledigungen sind
append-only `WateringEvent`s mit `special_care_task_id`/`special_care_kind`;
`WateringEvent::is_watering()` schließt sie aus, damit Gieß- und Düngetakt
unverändert bleiben. Düngen bleibt als stabile virtuelle Aufgabe
`FERTILIZE_TASK_ID = "fertilize"` aus dem bestehenden Düngetakt erhalten
(eigenes Snooze-Feld `Plant.fertilizer_snoozed_until`).

**Standard-Aufgaben je Wachstumsform** (`catalog/special.rs`,
`default_special_care_tasks`). Die Zahlen sind Erinnerungsintervalle in Tagen
mit Sommer-/Winterfaktor (Frühling/Herbst = 1,0, wie beim Gießplan);
Düngen ist nicht Teil der Vorlage, sondern kommt aus dem Düngetakt:

| Wachstumsform | Aufgaben (Basis-Tage, Sommer-/Winterfaktor) |
|---|---|
| `Foliage` | Blätter abwischen 21 (1,0 / 1,5), Drehen 14 (1,0 / 1,0), Schädlingskontrolle 30 (0,85 / 1,15) |
| `Aroid` | Blätter abwischen 14 (1,0 / 1,4), Besprühen 7 (1,0 / 0,7), Schädlingskontrolle 30 (0,85 / 1,15) |
| `Succulent`, `Cactus` | Drehen 21 (1,0 / 1,0), Schädlingskontrolle 30 (0,85 / 1,15) |
| `Carnivorous` | keine (destilliertes Wasser, nicht düngen, empfindliche Blätter) |
| `Herb` | Rückschnitt 10 (0,8 / 1,4), Schädlingskontrolle 14 (0,85 / 1,15) |
| `Vegetable` | Rückschnitt 14 (0,85 / 1,5), Schädlingskontrolle 7 (0,85 / 1,15) |
| `Bulb` | Schädlingskontrolle 14 (0,85 / 1,15) |
| `Citrus` | Blätter abwischen 21 (1,0 / 1,5), Schädlingskontrolle 14 (0,85 / 1,15), Rückschnitt 30 (0,85 / 1,5) |
| `Fern` | Besprühen 3 (1,0 / 0,7), Rückschnitt 30 (0,85 / 1,5) |
| `Palm` | Besprühen 14 (1,0 / 0,7), Schädlingskontrolle 14 (0,85 / 1,15) |
| `Orchid` | Rückschnitt 14 (0,9 / 1,2), Schädlingskontrolle 30 (0,85 / 1,15) |
| `Flowering` | Rückschnitt 14 (1,0 / 1,2), Drehen 14 (1,0 / 1,0) |
| `Woody` | Blätter abwischen 14 (1,0 / 1,5), Schädlingskontrolle 30 (0,85 / 1,15) |

Artspezifische Abweichungen aus den vorhandenen Pflegehinweisen:
Bogenhanf Blätter abwischen 30 (1,0 / 1,5); Gummibaum/Geigenfeige/Feigenbaum
Blätter abwischen 14 (1,0 / 1,5), Feigenbaum zusätzlich Schädlingskontrolle
14; Dracaena Blätter abwischen 21 (1,0 / 1,5); Samt-Geldbaum und Hoya
Schädlingskontrolle 14 (0,85 / 1,15, Hoya wegen der dichten Blattunterseiten);
Tradescantia/Syngonium Rückschnitt 14 (0,85 / 1,4); Calathea/Maranta
Besprühen 5 (1,0 / 0,7, hohe Luftfeuchte); Pilea Drehen 7 (1,0 / 1,0);
Einblatt (Peace Lily) Besprühen 7 (1,0 / 0,7) ohne Drehen.

Faktoren über 1,0 bedeuten **seltener** (weniger Wachstum bzw. mehr Ruhe), unter
1,0 **häufiger**: Schädlingskontrolle und Rückschnitt im Sommer häufiger als im
Winter, Blätter abwischen im Winter seltener; Besprühen im Winter häufiger
(Heizungsluft), was dem etablierten Hinweis „im Winter auf Luftfeuchte achten"
entspricht. Eigene Aufgaben starten ohne Saisonfaktoren und sind bis zur
ersten Erledigung fällig; zusätzlich manuell angelegte eingebaute Aufgaben
bekommen die Formationsfaktoren ihrer Art. **Umtopfen** ist als eigene
Aufgabe manuell zuzufügen (nicht Teil der Standardvorlagen, weil der Bedarf
von Topfgröße/Alter abhängt; die Pflegehinweise nennen bereits „alle 1–2 Jahre
im Frühjahr" bzw. „alle 3–4 Jahre"): Default-Intervall 730 Tage ohne
Saisonfaktor, Anleitung nennt Frühjahr, frisches drainierendes Substrat und
kein Düngen für einige Wochen danach (wie in den Pflegehinweisen).

**Lebenszyklus:** Beim Anlegen (`plant_add`) werden die Aufgaben der Art
übernommen und je Aufgabe ein Seed-Event am initialen Gießdatum (bzw. jetzt)
angelegt, damit nicht sofort alles fällig ist; die Schema-v5-Migration macht
dasselbe einmalig für Bestandspflanzen (deterministische IDs
`default:<kind>` und deterministische Seed-Event-IDs, `updated_at` bleibt
unberührt). Eine Aufgabe gilt als fällig, wenn `letzte Erledigung +
effektives Intervall` erreicht ist (nie erledigt = jetzt); ein Snooze
verschiebt nur diese Aufgabe um 1–10 Tage ohne Event, Erledigen legt das
append-only Event an und löscht das Snooze. `Store::special_care_due` liefert
alle fälligen Aufgaben (Düngen im 3-Tage-Fenster) sortiert nach Datum/Pflanze;
bei aktiver Pflegepause oder ausgeschalteter Spezialpflege
(`Settings.special_care_enabled`, reiner Gießmodus) ist die Liste leer, die
gespeicherten Aufgaben bleiben aber erhalten. Aufgaben-Update/-Entfernen
rufen `Plant::touch()`; die Historie bleibt append-only, auch wenn eine
Aufgabe später entfernt wird. Backup und SAF-Sync transportieren Aufgaben
(LWW an der Pflanze) und Events mit.

### Adaptives Intervall

Die Intervalle aus dem Katalog sind **Vorschläge**, kein Gesetz: Manche Pflanze
steht am Südfenster, manche im zugigen Flur. Deshalb vergleicht die App den
**tatsächlichen** Rhythmus mit dem Plan (`trend.rs`):

- Grundlage sind die Abstände zwischen echten Gieß-Ereignissen
  (`Store::watering_gaps`). Düngen zählt nicht als Gießen, und mehrere
  Gießungen am selben Tag zählen als eine.
- Erst wenn die **letzten drei** Abstände **alle** in dieselbe Richtung
  abweichen (mindestens ein Tag früher bzw. später), gibt es einen Vorschlag.
  Zwei Ausreißer oder ein gemischter Rhythmus lösen nichts aus.
- Der Vorschlag nennt den beobachteten Rhythmus („tatsächlich alle 10 statt 15
  Tage") und das Intervall, das danach in der Liste steht. Gerundet wird
  **kaufmännisch** (halbe Tage aufwärts), nie abgeschnitten.
- Angepasst wird das **Basisintervall proportional**
  (`base * Ø-Abstand / interval_days`), damit die saisonale Spreizung erhalten
  bleibt: im Dezember ist das effektive Intervall oft doppelt so lang wie die
  Basis, „5 Tage früher" heißt dann nur 2 Tage Basisänderung.
- Ablehnen merkt sich den konkreten Wert (`trend_dismissed_days`): derselbe
  Vorschlag kommt nicht wieder, ein anderer schon. Übernehmen setzt
  `trend_baseline_at`, damit die bereits eingerechnete Historie nicht sofort
  den Gegenvorschlag erzeugt.
- Gefragt wird **einmal pro App-Start** und der Reihe nach (mehrere Pflanzen
  hintereinander), nie während ein anderer Dialog offen ist.

Die beiden Anfangsdaten lassen sich auch **beim Bearbeiten** korrigieren:
`plant_record_watering_at` bzw. `plant_seed_fertilization` legen dazu je ein
append-only Event am gewählten Datum an; `refresh_schedules` aktualisiert das
abgeleitete `interval_days`, und Fälligkeit/Überfälligkeit folgen automatisch
aus dem neuen letzten Datum (der „aktuelle Zyklus" passt sich an). Da die
Events nach `occurred_at` ausgewertet werden, bestimmt das **späteste** Datum
den Zyklus.

Die Kopfzeile zeigt in allen Sprachen zwei Zeilen `Gießen: N` /
`Spezialpflege: N` (ohne App-Namen). Gießen ist **blau**, Spezialpflege
(inklusive Düngen) **bräunlich** eingefärbt.

### Deutsche Anzeigetexte

Alle deutschen Pflegetexte und Artnamen im Katalog verwenden **ä/ö/ü/ß**
(`gießen`, `Blätter`, `Frühjahr`, `Staunässe`, `Grünlilie`), keine
ASCII-Umschreibungen wie `ae`/`oe`/`ue`/`ss`. Keys, Identifier und
Code bleiben bewusst ASCII. `crates/water-me-core/tests/display_text.rs`
prüft mit `fixtures/german-transliterations.txt`, dass keine bekannten
Umschreibungen zurückkehren, dass der Katalog Umlaute enthält und dass die
anderen Sprachdateien ihre Diakritika behalten. Bei neuen Umschreibungen
die Fixture ergänzen.

## Saisonale Profile pro Pflanze & Neuberechnung

Früher hatte jede Pflanze nur zwei Faktoren (Sommer/Winter) und ein beim
Anlegen **eingefrorenes** `interval_days`. Jetzt:

- **4-Jahreszeiten-Profil pro Pflanze**: `WateringSchedule.seasonal_factors`
  enthält Frühling, Sommer, Herbst, Winter. Frühling/Herbst sind als Mittelwert
  zwischen neutral (1,0) und dem recherchierten Sommer-/Winter-Extrem
  abgeleitet — dokumentierte Herleitung, keine geratenen Werte. Jede Pflanze
  speichert ihre **eigene Kopie**, ein Override wirkt nie auf andere Pflanzen.
- **Stabiles Basisintervall**: `base_interval_days` ist der vom Nutzer bzw. der
  Art gewählte Wert. `interval_days` ist dagegen das **abgeleitete** effektive
  Intervall für Land + aktuellem Monat — die UI zeigt dieses.
- **Automatische Neuberechnung**: `Store::refresh_schedules(now)` schreibt
  `interval_days` neu, wenn sich Monat oder Land geändert haben. Es läuft bei
  jedem `Store::open` (App-Start), in `configureClimate(country)`
  (Landeswechsel) und per `refreshSchedules()`-FFI bei `onResume`
  (Monatswechsel bei laufender App). `due()` rechnet zusätzlich immer live aus
  dem Profil, selbst wenn noch nicht neu geschrieben wurde.
- **Schema v2**: Bestandsdatenbanken erhalten beim Öffnen automatisch ein Profil
  (aus dem Katalog, falls `species_key` bekannt, sonst aus dem gespeicherten
  Intervall). `refresh_schedules` berührt `updated_at` **nicht** — abgeleitete
  Daten sollen keine Sync-Konflikte erzeugen.
- **Schema v3**: `Plant.location` + `Plant.air_conditioned`. Die Migration
  kopiert das alte globale `Settings.air_conditioned` **einmal** auf alle
  vorhandenen Pflanzen (Standort bleibt `indoor`, weil das dem alten Modell
  entspricht) und lässt das Feld danach als totes Legacy-Feld stehen, damit
  ältere Backups weiter validieren. Die Saisonfaktoren werden nicht umgeschrieben
  (Bestandsprofile behalten ihre Zimmer-Werte), neue und per
  `set_plant_profile` verschobene Pflanzen bekommen die Standort-Faktoren.
- **Schema v4**: `Plant.light` wird einmalig aus der Art gefüllt (vorher gab
  es keinen Weg, es zu setzen) und das gespeicherte Saisonprofil für alle
  Pflanzen neu berechnet (Lichtfaktor + Heizung); `Plant.heated_in_winter`
  startet als `false`, ganzjährig draußen stehende Pflanzen verlieren A/C und
  Heizung (Invariante). `updated_at` bleibt unangetastet.
- **Schema v5**: Bestandspflanzen mit bekannter Art erhalten die
  Special-Care-Vorlagen aus `catalog/special.rs` und je Aufgabe ein
  deterministisches Seed-Event (Start bei „jetzt", damit der Zyklus beginnt);
  Gießereignisse und `updated_at` bleiben unverändert. Eigene Aufgaben und
  bereits vorhandene Aufgaben werden nicht überschrieben.
- **Schema v6**: `Plant.diary_photos` für zusätzliche Tagebuchfotos
  (`id`, optionaler lokaler `path`, `added_at`); das alte Einzelfoto bleibt
  als `photo_path` das Profilfoto und erscheint im Tagebuch zuerst. Die
  Migration entfernt nur leere/doppelte Foto-IDs und lässt `updated_at`
  unberührt.

## bewusste Entscheidungen

- **Keine eingebauten Pflanzenfotos.** Wie im Original fotografiert der
  Nutzer seine eigene Pflanze — aber **direkt im Hinzufügen-Dialog** (`TakePicture`
  + `FileProvider`), nicht erst danach. Es wird nur ein Pfad gespeichert;
  `PhotoStore.kt` verkleinert vorher auf max. 1600 px und komprimiert als
  JPEG (Qualität 82, EXIF-Drehung angewendet), statt das Original zu behalten.
  Das Foto dient in der Liste als **Kartenhintergrund** (dunkler Scrim,
  überfällig rot getönt) und als Vorschau in den Dialogen — wie im Original.
- **Detailansicht, Fotoausschnitt und Zimmer-Vorschläge (rc19).**
  - Antippen einer Pflanzenzeile öffnet eine **schreibgeschützte
    Detailansicht** (`PlantDetailDialog.kt`) mit schmalem Fotoband, Art,
    Zimmer, Pflegehinweisen, Special-Care-Aufgaben sowie zuletzt
    gegossen/gedüngt aus `plant_schedule()`; „Bearbeiten" wechselt in den
    bestehenden Bearbeiten-Dialog. Gießen/Snooze bleiben direkt in der Zeile,
    die Spezialpflege öffnet ihren Aufgaben-Dialog.
  - Der **Kartenausschnitt** eines Fotos ist pro Pflanze als
    `Plant.photo_focus_x` / `photo_focus_y` (0..1, Default 0,5) gespeichert
    (`#[serde(default)]`, daher kein DB-Schema-Schritt und alte Backups bleiben
    lesbar). Nach Kamera-/Galeriewahl zeigen Hinzufügen **und** Bearbeiten einen
    ziehbaren Vorschau-Band; der Ausschnitt gilt identisch für Listenkarte und
    Detailband. Im Bearbeiten-Dialog lässt sich das Foto zudem ersetzen oder
    entfernen; die alte Datei wird erst nach erfolgreichem Speichern gelöscht,
    verworfene Neuaufnahmen werden beim Schließen aufgeräumt.
  - Die Zimmer-Eingabe zeigt **Vorschläge aus bereits verwendeten Zimmern**
    (Filter-Chips unter dem Feld, passend zum getippten Text); die Liste
    leitet sie aus den vorhandenen Pflanzen ab, es gibt keine neue Tabelle.
- **Vorschläge starten mit den bekannten Einträgen** — inzwischen 201 Arten,
  inkl. Aliasen: „Bogenhanf", „Sansevieria", „Schwiegermutterzunge", „Snake
  Plant", „Ufopflanze", „Geigenfeige", „Usambaraveilchen" … →
  `catalog::suggest()` (DE) bzw. `catalog::suggest_in(query, Language::En)`.
- **Umtopfen ohne eigenes Feature**: als Hinweis in `care_notes` (siehe oben).
- **Bestehende Datenbanken** werden beim Öffnen über `catalog_version`
  automatisch um neue Built-in-Arten ergänzt; nutzerdefinierte Arten bleiben
  erhalten.
- **Alles überschreibbar**: Gießintervall, Menge, Düngeintervall und
  Pflegehinweise sind editierbare Felder; leere Felder → Katalogwert.
- **Spezialpflege statt separatem Düngen-Button**: Düngen ist eine virtuelle
  Aufgabe (`fertilize`) im Special-Care-Bündel; alle Aufgaben sind
  Erinnerungs-Vorschläge mit eigenen Saisonfaktoren, per Pflanze anpassbar
  und im reinen Gießmodus komplett ausgeblendet. Die Historie bleibt als
  append-only Events erhalten, auch wenn eine Aufgabe später entfernt wird.
- **Standort statt „Zimmerpflanze"**: Drei Standorte (drinnen / saisonal /
  ganzjährig draußen) und A/C **pro Pflanze**, nicht global. Ein Balkon im
  Sommer und ein Fensterbrett im Winter sind derselbe Topf — deshalb
  `OutdoorSeasonal` mit automatischem Rückfall auf das Indoor-Profil in der
  kalten Jahreszeit, statt den Nutzer zweimal im Jahr umstellen zu lassen.
- **Licht wiederverwendet statt neues Feld.** `Plant.light` (`LightLevel`)
  gab es bereits pro Pflanze; draußen ist „volle Sonne / Halbschatten" der
  dominante Verdunstungsfaktor. Statt ein zweites „Außenlicht"-Feld
  einzuführen, füllt die Art es beim Anlegen vor und der Dialog erlaubt das
  Überschreiben; drinnen bleibt der Wert reine Information.
- **Heizung als eigener Haken, nicht A/C.** Die Klimaanlage wirkt im Sommer
  auf die Temperatur, die Heizung im Winter auf die Luftfeuchte — in Europa
  ist Letztere der größere Effekt. Deshalb `heated_in_winter` (nur drinnen und
  bei saisonal draußen stehenden Pflanzen, nie ganzjährig draußen) mit einem
  eigenen Winterfaktor ×0,85; die App entscheidet das bewusst so, statt A/C
  überzustrapazieren.
- **Empfehlungen kennen den geplanten Standort**: `species_catalog` bekommt
  `location`, `air_conditioned`, `light` und `heated_in_winter` aus dem
  Anlegen-Dialog, damit die Vorschau im Dialog schon das richtige
  Saisonprofil zeigt (nichts wird in Kotlin nachgerechnet).
- **Frost-Warnung nach Landes-/Zonenwechsel erneut.** Die einmalige
  Bestätigung pro Sitzung gilt nur für das damalige Klima; ein Wechsel des
  Landes oder der USDA-Zone setzt sie zurück, weil bestehende Außenpflanzen
  sonst mit einem veralteten Urteil weiterlaufen würden.
- **Winterhärte ist ein Hinweis, keine Sperre.** Die App warnt (Frost,
  Jungpflanze, fehlende Zone), lässt aber jede Kombination zu — der Nutzer
  kennt seinen geschützten Innenhof besser als eine Länder-Tabelle. Wo die
  Zone fehlt, wird **nicht geraten**: lieber kein Hinweis als ein falscher.
- **Konservative Härtung**: Bänder liegen eher zu kalt als zu warm, und
  Topfpflanzen frieren früher als ausgepflanzte. `VeryHardy` bei −30 °C, damit
  eine Minze in Finnland nicht dauerhaft gewarnt wird.

## Mehrsprachigkeit (6 volle + 16 UI-only-Sprachen)

**Keine neuen Pflegewerte, in keiner Sprache.** Alle Übersetzungen sind reine
Präsentationsschichten: `catalog.rs` (Deutsch) bleibt kanonisch, Intervalle,
Mengen, Saisonfaktoren, Wasserqualität, Licht — und damit die **Quellenlage
oben** — sind überall identisch. Übersetzt wird nur benannter Text, es wird
nichts Neues behauptet oder geraten.

| Stufe | Sprachen | Umfang |
|---|---|---|
| **A** | DE | 101 kanonische, recherchierte Profile (26 einzeln + 75 Wachstumsform) |
| **B** | EN | `catalog/en.rs`: eigene Pflegehinweise/Symptome für die 26 recherchierten + Sonderarten, 14 übersetzte Wachstumsform-Texte (`en::form_text`) für den Rest; 101 englische Namen + Aliase |
| **C** | FR, ES, ZH (vereinfacht), TL | `catalog/species_{fr,es,zh,tl}.rs`: **artspezifische Pflegehinweise und Symptome** für die 26 recherchierten + 12 Sonderarten (Venusfliegenfalle, Calamondin, Basilikum, Minze, Speisezwiebel, Begonie, Sternwurz …), aus den EN-Texten übersetzt. `catalog/tier2.rs` liefert je 101 Artnamen + 14 übersetzte Wachstumsform-Texte für die übrigen Einträge; `catalog/forms.rs` + `growth_form()` ordnen jedem der 101 Keys eine Form zu |
| **D (UI-only)** | IT, NL, PT, PT-BR, SV, RU, PL, UK, CS, TR, JA, KO, AR, HI, ID, VI | Android-UI übersetzt, **Katalog auf Englisch** (`Language::UiOnly` zweigt `localized()` auf die EN-Texte ab). Bewusst gemischtsprachig, dokumentiert |

**Stufe C ist jetzt gleichwertig zu DE/EN**: auch FR/ES/ZH/TL enthalten die
artspezifischen Feinheiten (z. B. „Monstera braucht einen Moosstab",
„Calathea faltet abends die Blätter", „Venusfliegenfalle nur destilliertes
Wasser, niemals düngen"). Wo kein etablierter Trivialname existiert, wird der
**botanische Name** verwendet (z. B. `Orostachys`, `Graptopetalum`) statt
eines geratenen. Einige Tagalog-Namen sind authentisch: Kalamansi
(Calamondin), Balanoi (Basilikum), Wansoy (Koriander), Sibuyas, Bawang,
Kamatis, Gumamela.

- **Alle Sprachen gleichwertig überschreibbar.** Autofill kopiert den Text
  in der beim Anlegen aktiven Sprache in die Pflanze; ein späterer
  Sprachwechsel schreibt Bestandspflanzen nicht um.
- **Suche**: `catalog::suggest_in(query, language)` trifft in jeder
  Fremdsprache zusätzlich die deutschen und englischen Namen/Aliase, damit
  Umsteiger ihre gewohnten Begriffe weiterfinden. Die CLI nutzt weiter
  `suggest()` (deutsch).
- **Android**: `values/` (DE, zugleich Fallback) + `values-{en,fr,es,zh,tl}/`
  + `values-b+fil/` + 16 weitere `values-xx/`; die Sprache folgt der
  Geräte-/App-Sprache, Region/Skript wird auf die Hauptsprache abgebildet,
  unbekannte Locales → Deutsch.

Tests in `catalog.rs`, `catalog/tier2.rs` und `water-me-ffi` sichern ab, dass
alle 201 Keys in **allen sechs vollen Sprachen** vollständige Namen und
Pflegetexte haben, die 38 artspezifischen Einträge in FR/ES/ZH/TL eigene
Texte besitzen, keine deutschen Reste durchsickern (`Umtopfen` / deutsche
ASCII-Umschreibungen), UI-only-Sprachen exakt den EN-Katalog liefern und alle
Zahlenwerte identisch sind. Der Guard-Test `display_text.rs` verhindert
außerdem, dass deutsche Anzeigetexte wieder auf `ae`/`oe`/`ue` zurückfallen.

## Offen / nächste Schritte

- Stufe D: Katalog-Übersetzungen für die 16 UI-only-Sprachen nachziehen
  (derzeit EN-Fallback), wo gewünscht
- Stufe-B-Arten (Wachstumsform-Profile) mit eigenen Quellen und
  artspezifischen Pflegehinweisen/Symptomen nachziehen, wo gewünscht
- Echte Topfgröße / Substrat / Lichtmessung in die Intervallberechnung
- Manuelles Umschalten des Landes in den Einstellungen (aktuell automatisch
  aus der Geräte-Locale)
- Live-Validierung der Intervalle mit echten Gießprotokollen
