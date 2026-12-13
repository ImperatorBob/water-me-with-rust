# Pflanzen-Pflegedaten — Recherche

Stand: Dezember 2026. Grundlage für den Arten-Katalog in
`crates/water-me-core/src/catalog.rs` und das automatische Ausfüllen beim
Hinzufügen einer Pflanze. **Alle Werte sind Startwerte und vom Benutzer
überschreibbar** — sie ersetzen keine Prüfung der Erde mit dem Finger.

## Quellen

Hortikulturelle Beratungsstellen und etablierte Ratgeber (keine Foren):

- **RHS** (Royal Horticultural Society): Pflegeanleitungen Bogenhanf, Grünlilie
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
| Weihnachtskaktus (`holiday-cactus`) | 10 T | ×0,8 / ×1,3 | 21 T | Leitung | Knospen nicht austrocknen lassen; Kurztag für Blüte |
| Orchidee (`orchid`) | 7 T | ×0,85 / ×1,3 | 14 T | gefiltert | Rinde statt Erde, **keine Eiswürfel** |
| Schwertfarn (`boston-fern`) | 3 T | ×0,8 / ×1,4 | 30 T | gefiltert | nie austrocknen, hohe Luftfeuchte |
| Birkenfeige (`weeping-fig`) | 9 T | ×0,85 / ×1,8 | 30 T | Leitung | Blattabwurf bei Umstellen/Zugluft |
| Wachsblume (`hoya`) | 12 T | ×0,75 / ×1,8 | 30 T | Leitung | blüht leicht beengt, Blütenstand nicht entfernen |
| Usambaraveilchen (`african-violet`) | 6 T | ×0,9 / ×1,3 | 14 T | gefiltert | **von unten gießen**, Krone trocken halten |
| Schusterpalme (`cast-iron-plant`) | 14 T | ×0,8 / ×1,8 | 90 T | Leitung | extrem robust, mag keine Wurzelstörung |
| Dreimasterblume (`tradescantia`) | 5 T | ×0,8 / ×1,5 | 30 T | Leitung | einkneifen gegen Vergeilen |
| Purpurtute (`syngonium`) | 7 T | ×0,85 / ×1,6 | 30 T | Leitung | Blattform ändert sich mit dem Alter, giftig |
| Bergpalme (`parlor-palm`) | 7 T | ×0,8 / ×1,6 | 30 T | gefiltert | Spinnmilben-Vorsorge, nicht übertopfen |

Jede Art hat eigene Aliase für die Vorschläge (z.B. „Ufopflanze", „Chinese Money
Plant", „Pfannkuchenpflanze" → `pilea`; „Orchidee", „Phalaenopsis" → `orchid`).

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

## bewusste Entscheidungen

- **Keine eingebauten Pflanzenfotos.** Wie im Original fotografiert der
  Nutzer seine eigene Pflanze — aber **direkt im Hinzufügen-Dialog** (`TakePicture`
  + `FileProvider`), nicht erst danach. Es wird nur ein Pfad gespeichert.
- **Vorschläge starten mit den bekannten Einträgen** — inzwischen 25 Arten,
  inkl. Aliasen: „Bogenhanf", „Sansevieria", „Schwiegermutterzunge", „Snake
  Plant", „Ufopflanze", „Geigenfeige", „Usambaraveilchen" … → `catalog::suggest()`.
- **Umtopfen ohne eigenes Feature**: als Hinweis in `care_notes` (siehe oben).
- **Bestehende Datenbanken** werden beim Öffnen über `catalog_version`
  automatisch um neue Built-in-Arten ergänzt; nutzerdefinierte Arten bleiben
  erhalten.
- **Alles überschreibbar**: Gießintervall, Menge, Düngeintervall und
  Pflegehinweise sind editierbare Felder; leere Felder → Katalogwert.
- **Dünge-Erinnerung**: `fertilizer_interval_days` + `fertilize()`-Event;
  `stats().fertilizer_due` zählt fällige Pflanzen.

## Offen / nächste Schritte

- Weitere Arten (Philodendron, Dieffenbachie, Alocasia, Strelitzia, Aglaonema,
  Yucca, Schefflera, Anthurium …) — gleiche Datenstruktur, neue
  `SpeciesCare`-Einträge; `catalog_version` verteilt sie automatisch
- Echte Topfgröße / Substrat / Lichtmessung in die Intervallberechnung
- Manuelles Umschalten des Landes in den Einstellungen (aktuell automatisch
  aus der Geräte-Locale)
- Live-Validierung der Intervalle mit echten Gießprotokollen
