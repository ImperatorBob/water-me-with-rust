use super::Text;

pub const DISCLAIMER: &str = "Anhaltspunkte zur Selbsteinschätzung, keine Ferndiagnose. Bei starkem oder unklarem Befall hilft eine Gärtnerei oder eine Pflanzenfachstelle weiter.";

pub const TEXTS: &[Text] = &[
    Text {
        title: "Gelbe Blätter",
        signs: &[
            "Ältere, untere Blätter vergilben gleichmäßig",
            "Junge Blätter bleiben grün oder wirken blass",
            "Bei nasser Erde welken die Blätter zusätzlich oder fallen ab",
        ],
        causes: &[
            "Zu viel Wasser und verdichtete, dauerhaft nasse Erde",
            "Mangel an Nährstoffen oder Düngen im falschen Rhythmus",
            "Zu wenig Licht, besonders im Winter",
        ],
        actions: &[
            "Erde vor dem nächsten Gießen mit dem Finger prüfen und erst gießen, wenn sie abgetrocknet ist",
            "Blattunterseiten auf Schädlinge kontrollieren",
            "Gelbe Blätter entfernen und die Düngung an die Wachstumszeit anpassen",
        ],
        prevention: &[
            "Topf mit Abzugsloch und durchlässigem Substrat verwenden",
            "Einen hellen Standort mit indirektem Licht wählen",
        ],
    },
    Text {
        title: "Braune Blattspitzen",
        signs: &[
            "Spitzen und Ränder der Blätter werden trocken braun",
            "Häufig zuerst bei den ältesten Blättern sichtbar",
            "Manchmal mit einem gelben Hof um die braune Stelle",
        ],
        causes: &[
            "Trockene Heizungsluft oder zu niedrige Luftfeuchtigkeit",
            "Empfindlichkeit gegen Fluorid oder Chlor im Leitungswasser",
            "Unregelmäßiges Gießen oder zu viel Düngesalz im Substrat",
        ],
        actions: &[
            "Betroffene Spitzen mit einer sauberen Schere abschneiden",
            "Erde gleichmäßig feucht halten, ohne Staunässe zu erzeugen",
            "Bei empfindlichen Arten auf gefiltertes oder abgestandenes Wasser wechseln",
        ],
        prevention: &[
            "Die Pflanze von Heizkörpern und Zugluft fernhalten",
            "Dünger sparsam dosieren und im Winter pausieren",
        ],
    },
    Text {
        title: "Welke Blätter",
        signs: &[
            "Blätter hängen schlaff herunter, Stängel wirken weich",
            "Die Erde ist entweder knochentrocken oder klatschnass",
            "Nach dem Gießen erholt sich die Pflanze nicht immer",
        ],
        causes: &[
            "Zu lange Trockenheit",
            "Wurzelschäden durch anhaltende Nässe",
            "Hitzestau oder direkte Mittagssonne",
        ],
        actions: &[
            "Erde prüfen und bei Trockenheit gründlich durchdringen",
            "Bei nasser Erde die Pflanze sofort aus dem Übertopf nehmen und abtropfen lassen",
            "Die Pflanze vorübergehend schattiger und luftiger stellen",
        ],
        prevention: &[
            "Den Gießrhythmus an Topfgröße, Standort und Jahreszeit anpassen",
            "Das Abzugsloch frei halten und überschüssiges Wasser entfernen",
        ],
    },
    Text {
        title: "Wurzelfäule und Staunässe",
        signs: &[
            "Die Erde riecht modrig, Wurzeln sind braun, weich oder schmierig",
            "Blätter welken trotz feuchter Erde",
            "Die Stängelbasis wirkt dunkel und weich",
        ],
        causes: &[
            "Dauerhaft nasse Erde und fehlender Wasserabzug",
            "Topf ohne Abzugsloch oder zu große Topfgröße",
            "Kaltes Wasser bei niedrigen Temperaturen",
        ],
        actions: &[
            "Die Pflanze austopfen und weiche sowie braune Wurzeln abschneiden",
            "Gesunde Wurzeln in frisches, durchlässiges Substrat setzen",
            "In den Folgetagen vorsichtig gießen und nicht düngen",
        ],
        prevention: &[
            "Nur gießen, wenn die Erde auch in der Tiefe abgetrocknet ist",
            "Töpfe mit Abzugsloch und luftigem Substrat verwenden",
        ],
    },
    Text {
        title: "Spinnmilben",
        signs: &[
            "Feine Gespinste an Blattunterseiten und Triebspitzen",
            "Helle Sprenkel, später graue oder gelbbraune Verfärbung",
            "Der Befall verstärkt sich bei trockener, warmer Luft",
        ],
        causes: &[
            "Trockene Luft und warme Standorte",
            "Einschleppung über neue Pflanzen",
            "Geschwächte Pflanzen nach Pflegefehlern",
        ],
        actions: &[
            "Die Pflanze isolieren und Blattunterseiten gründlich mit Wasser abspülen",
            "Befallene Blätter entfernen",
            "Bei starkem Befall ein zugelassenes Pflanzenschutzmittel gegen Spinnmilben einsetzen",
        ],
        prevention: &[
            "Die Luftfeuchtigkeit erhöhen und die Pflanze nicht zu trocken halten",
            "Neue Pflanzen vor dem Einstellen in Quarantäne prüfen",
        ],
    },
    Text {
        title: "Trauermücken",
        signs: &[
            "Kleine dunkle Mücken schweben über der Erde",
            "Weiße, dünne Larven in feuchter Erde",
            "Die Pflanze kümmert, Wurzeln können geschädigt werden",
        ],
        causes: &[
            "Dauerhaft feuchte Erde und organischer Dünger",
            "Feuchtigkeit im Übertopf oder im Untersetzer",
            "Einschleppung über kontaminierte Erde",
        ],
        actions: &[
            "Die Erdoberfläche abtrocknen lassen und Gelbtafeln aufstellen",
            "Die befallene Pflanze umtopfen oder die obere Erdschicht entfernen",
            "Bei Bedarf Nützlinge wie Raubmilben oder Nematoden einsetzen",
        ],
        prevention: &[
            "Die Erde zwischen den Gießgaben abtrocknen lassen",
            "Übertopf und Untersetzer regelmäßig leeren",
        ],
    },
    Text {
        title: "Wollläuse",
        signs: &[
            "Weiße, watteartige Klümpchen in Blattachseln und an Stielen",
            "Klebriger Honigtau auf den Blättern",
            "Der Wuchs stockt, Blätter verfärben sich",
        ],
        causes: &[
            "Einschleppung über neue Pflanzen oder Schnittblumen",
            "Gute Bedingungen in warmen, geschützten Räumen",
            "Unregelmäßige Kontrolle macht frühen Befall leicht übersehbar",
        ],
        actions: &[
            "Befallene Stellen vorsichtig mit einem Wattestäbchen und etwas Alkohol abtupfen",
            "Die Pflanze gründlich mit lauwarmem Wasser abspülen",
            "Bei starkem Befall Pflanzenschutzmittel oder Nützlinge einsetzen",
        ],
        prevention: &[
            "Neue Pflanzen isolieren und über mehrere Wochen beobachten",
            "Blattachseln bei der Kontrolle gezielt prüfen",
        ],
    },
    Text {
        title: "Schildläuse",
        signs: &[
            "Braune oder helle, fest sitzende Schilde an Stielen und Blättern",
            "Klebrige Blattoberfläche und rußartiger Belag",
            "Blätter vergilben und fallen ab",
        ],
        causes: &[
            "Einschleppung über neue Pflanzen",
            "Geschützte, warme Standorte",
            "Lange Vermehrungszeit ohne Kontrolle",
        ],
        actions: &[
            "Die Schilde mit einem weichen Tuch oder einer Zahnbürste entfernen",
            "Befallene Blätter und Triebe zurückschneiden",
            "Bei starkem Befall Pflanzenschutzmittel oder Nützlinge einsetzen",
        ],
        prevention: &[
            "Pflanzen regelmäßig auf klebrige Blätter prüfen",
            "Neue Pflanzen vor dem Zusammenstellen isolieren",
        ],
    },
    Text {
        title: "Thripse",
        signs: &[
            "Silbrige, streifige Flecken auf Blättern und Blüten",
            "Kleine, längliche Insekten oder dunkle Kotpunkte",
            "Blätter und Blüten verformen sich",
        ],
        causes: &[
            "Trockene, warme Luft und geschützte Standorte",
            "Einschleppung über neue Pflanzen oder Blüten",
            "Unbemerkter Befall in Blattachseln",
        ],
        actions: &[
            "Die Pflanze isolieren und befallene Blätter oder Blüten abschneiden",
            "Blattunterseiten mit Wasser abspülen",
            "Bei starkem Befall zugelassenes Pflanzenschutzmittel oder Nützlinge einsetzen",
        ],
        prevention: &[
            "Die Luftfeuchtigkeit verbessern und Pflanzen gut kontrollieren",
            "Neue Pflanzen vor dem Einstellen beobachten",
        ],
    },
    Text {
        title: "Blattläuse",
        signs: &[
            "Grüne, helle oder schwarze Läuse an Triebspitzen und Blattunterseiten",
            "Klebriger Honigtau und Ameisenbesuch",
            "Junge Blätter sind gekräuselt oder verkümmert",
        ],
        causes: &[
            "Nährstoffreiches, weiches Wachstum",
            "Einschleppung von draußen oder über neue Pflanzen",
            "Fehlende natürliche Gegenspieler drinnen",
        ],
        actions: &[
            "Den Befall mit kräftigem Wasserstrahl abspülen",
            "Stark befallene Triebspitzen abschneiden",
            "Bei starkem Befall Pflanzenschutzmittel oder Nützlinge einsetzen",
        ],
        prevention: &[
            "Pflanzen nicht zu üppig düngen",
            "Neue Pflanzen und Fensterpflanzen regelmäßig prüfen",
        ],
    },
    Text {
        title: "Sonnenbrand",
        signs: &[
            "Plötzliche helle, bleiche oder braune Flecken auf der Sonnenseite",
            "Die Flecken sind meist trocken und scharf begrenzt",
            "Betroffen sind vor allem junge oder frisch umgestellte Blätter",
        ],
        causes: &[
            "Plötzlicher Wechsel von Schatten in direkte Mittagssonne",
            "Junges Gewebe nach dem Austrieb oder Umtopfen",
            "Hitzestau hinter Glas",
        ],
        actions: &[
            "Die Pflanze sofort aus der direkten Sonne rücken",
            "Geschädigte Blätter nur entfernen, wenn sie faulen oder stören",
            "Nach der Umstellung langsam an helleres Licht gewöhnen",
        ],
        prevention: &[
            "Standortwechsel schrittweise über mehrere Tage vornehmen",
            "Für Schattenarten keinen Platz hinter Südglas wählen",
        ],
    },
    Text {
        title: "Überdüngung",
        signs: &[
            "Weiße Krusten oder Salzränder auf der Erde und am Topfrand",
            "Blattränder verbrennen oder Blätter welken trotz feuchter Erde",
            "Verbranntes oder gestauchtes Wurzelwerk",
        ],
        causes: &[
            "Zu häufige oder zu hohe Düngergaben",
            "Düngen im Winter oder bei ruhender Pflanze",
            "Düngerreste im Substrat ohne Ausspülen",
        ],
        actions: &[
            "Die zuletzt gedüngte Erde mit klarem Wasser gründlich durchspülen",
            "Bei starkem Schaden austopfen und alte Erde teilweise entfernen",
            "Vorübergehend auf Düngung verzichten",
        ],
        prevention: &[
            "Dünger nur in der Wachstumszeit und nach Packungsangabe dosieren",
            "Vor dem nächsten Düngen den Gießabstand einhalten",
        ],
    },
    Text {
        title: "Nährstoffmangel",
        signs: &[
            "Blätter wirken insgesamt blass und die Pflanze wächst nur schwach",
            "Ältere oder junge Blätter verfärben sich je nach Nährstoff unterschiedlich",
            "Kaum neuer Austrieb über längere Zeit",
        ],
        causes: &[
            "Zu seltenes Düngen oder ausgelaugtes Substrat",
            "Falscher pH-Wert, der Nährstoffe bindet",
            "Wurzelschäden, die die Aufnahme verhindern",
        ],
        actions: &[
            "Wachstumsphase und letzten Düngetermin prüfen",
            "Mit schwach dosiertem Volldünger nach Packungsangabe beginnen",
            "Bei Verdacht auf Wurzelschäden zuerst die Wurzeln kontrollieren",
        ],
        prevention: &[
            "In der Wachstumszeit ein angepasstes Düngeschema nutzen",
            "Das Substrat regelmäßig prüfen und rechtzeitig erneuern",
        ],
    },
    Text {
        title: "Lange, dünne Triebe",
        signs: &[
            "Große Abstände zwischen den Blättern, Triebe werden dünn und lang",
            "Die Pflanze neigt sich zu einem hellen Fenster",
            "Blüten und Blätter bleiben klein",
        ],
        causes: &[
            "Zu wenig Licht, besonders im Winter",
            "Zu warmer Standort ohne ausreichende Helligkeit",
            "Zu viel Dünger im Verhältnis zum Licht",
        ],
        actions: &[
            "Einen helleren Standort wählen oder eine Pflanzenlampe einsetzen",
            "Lang gewordene Triebe zurückschneiden",
            "Für kompaktes Wachstum sorgen und Ableger als Ersatz ziehen",
        ],
        prevention: &[
            "Die Pflanze regelmäßig drehen und ausreichend Licht geben",
            "Die Düngung an Licht und Wachstumsphase anpassen",
        ],
    },
    Text {
        title: "Blattabfall",
        signs: &[
            "Viele Blätter fallen innerhalb kurzer Zeit ab",
            "Oft zunächst grüne Blätter, manchmal mit gelber Zone am Stiel",
            "Bei manchen Arten plötzlich nach einem Standortwechsel",
        ],
        causes: &[
            "Plötzliche Änderung von Licht, Temperatur oder Zugluft",
            "Stark wechselnde Feuchtigkeit oder Trockenstress",
            "Umstellung auf einen neuen Platz nach dem Kauf",
        ],
        actions: &[
            "Den Standort stabilisieren und Zugluft sowie Heizkörpernähe vermeiden",
            "Die Erde gleichmäßig feucht halten, nicht überschwemmen",
            "Die Pflanze beobachten und erst nach der Erholung wieder düngen",
        ],
        prevention: &[
            "Standortwechsel vermeiden, besonders in der Wachstumszeit",
            "Beim Kauf auf gleichmäßige Bedingungen achten",
        ],
    },
    Text {
        title: "Knospenabfall",
        signs: &[
            "Blütenknospen werden gelb oder braun und fallen ab",
            "Bereits kleine Knospen vertrocknen vor dem Öffnen",
            "Die Blätter können gleichzeitig hängen",
        ],
        causes: &[
            "Trockenheit oder Staunässe während der Knospenbildung",
            "Plötzliche Licht- oder Temperaturänderung",
            "Zu niedrige Luftfeuchtigkeit oder Zugluft",
        ],
        actions: &[
            "Den Standort ruhig halten und gleichmäßig gießen",
            "Trockene Luft von Heizkörpern und Zugluft fernhalten",
            "Keine Standortwechsel vor dem Aufblühen",
        ],
        prevention: &[
            "Während der Knospenphase besonders auf stabile Bedingungen achten",
            "Den Wasserbedarf an der Erde prüfen statt nach Kalender zu gießen",
        ],
    },
];
