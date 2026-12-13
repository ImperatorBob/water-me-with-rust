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

## Katalog (die 8 Einträge, die die App schon kennt)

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

`Store::due()` verwendet dieselbe Hemisphären-Logik, damit die Fälligkeit
übers Jahr konsistent bleibt. `speciesCatalog(country, month)` liefert die
konkrete Empfehlung (`recommended_interval_days`) für die UI.

## bewusste Entscheidungen

- **Keine eingebauten Pflanzenfotos.** Wie im Original fotografiert der
  Nutzer seine eigene Pflanze — aber **direkt im Hinzufügen-Dialog** (`TakePicture`
  + `FileProvider`), nicht erst danach. Es wird nur ein Pfad gespeichert.
- **Vorschläge starten mit den bekannten Einträgen** (8 Arten), inkl. Aliasen:
  „Bogenhanf", „Sansevieria", „Schwiegermutterzunge", „Snake Plant",
  „Grünlilie", „Peace Lily", „Gummibaum" … → `catalog::suggest()`.
- **Alles überschreibbar**: Gießintervall, Menge, Düngeintervall und
  Pflegehinweise sind editierbare Felder; leere Felder → Katalogwert.
- **Dünge-Erinnerung**: `fertilizer_interval_days` + `fertilize()`-Event;
  `stats().fertilizer_due` zählt fällige Pflanzen.

## Offen / nächste Schritte

- Artenvielfalt erweitern (Calathea, Maranta, Orchideen, Ficus lyrata …) —
  gleiche Datenstruktur, neue `SpeciesCare`-Einträge
- Echte Topfgröße / Substrat / Lichtmessung in die Intervallberechnung
- Monatliche Neuberechnung bestehender Pflanzen, wenn das Land wechselt
- Live-Validierung der Intervalle mit echten Gießprotokollen
