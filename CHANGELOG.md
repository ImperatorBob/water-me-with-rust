# Changelog

Alle nennenswerten Änderungen an Water Me. Versionierung ab 1.0 nach SemVer
(`versionName`), `versionCode = major * 10000 + minor * 100 + patch`.

## [1.0.0] – 2027-01-02

Erste stabile Version auf Basis des Stands `v0.1.0-rc56`.

### Android-App

- Pflanzenverwaltung mit 201 Arten, 4-Jahreszeiten-Profilen, Standort, Licht,
  Winterheizung und Klimatisierung pro Pflanze.
- Gieß-, Dünge- und Spezialpflege-Erinnerungen inklusive Snooze, adaptivem
  Intervall, Urlaubsmodus, Pflegekalender und Sammelaktionen.
- Benachrichtigungen mit Schnellaktionen („Gegossen“, „Später gießen“) und
  täglicher Erinnerung zur eingestellten Uhrzeit, auch im Doze-Betrieb.
- Foto-Auswahl per Kamera/Galerie mit Komprimierung, Pflanzen-Tagebuch und
  Profilfoto.
- Symptom-Ratgeber, Lichtmessung, Topf-/Substrat-Empfehlung, Sammlungsfelder,
  Statistik, CSV-Export, PDF-Etiketten/QR-Codes und Pflanzensitter-PDF.
- 6 vollständige Sprachen plus 16 UI-only-Sprachen; Hell/Dunkel/System-Design;
  Startbildschirm-Widget; Tablet-/Landscape-Kachelansicht.

### Synchronisierung und Backup

- SAF-Ordner-Sync ohne OAuth-Client-ID (Google Drive, OneDrive, Nextcloud,
  lokal) mit eigener Datei pro Gerät **und** gemeinsamer
  `water-me-sync.json`.
- Zusammenführen mehrerer gleichnamiger Dateien, erneutes Lesen/Mergen vor dem
  Überschreiben, Warten auf verzögerte Ordnerlisten.
- Foto-Sync mit inhaltsadressierten Namen, Providersuche bei unvollständigen
  Listen und Inline-Übertragung über die gemeinsame JSON, wenn der Anbieter
  Dateien ausblendet.
- Konfliktmeldung mit Quittierung; JSON-Export/Import über den Dateipicker;
  optionaler AES-256-GCM-Backup-Schutz für CLI/Desktop.

### Zuverlässigkeit

- Fälligkeiten werden in lokalen Kalendertagen geplant.
- Erinnerungen kommen höchstens einmal pro Tag zur gewählten Uhrzeit; ein
  verpasster Alarm wird nachgeholt, erledigte Benachrichtigungen verschwinden
  sofort bzw. nach dem nächsten Sync.
- Ereignisprotokoll in der App mit Diagnose-Bericht und Log-Kopie.

## Frühere Test-Builds

- **v0.1.0-rc56** – Erinnerung nur zur gewählten Uhrzeit, erledigte
  Benachrichtigungen entfernen.
- **v0.1.0-rc55** – Fälligkeit in Kalendertagen, gemeinsame Sync-Datei,
  Duplikat-Merging und Provider-Suche.
- **v0.1.0-rc54** – eigener Sync-Snapshot pro Gerät.
- **v0.1.0-rc45–rc53** – Foto-Sync, Inline-Fotos, SAF-Grant-Prüfung,
  Ereignisprotokoll, Backup-Basisreparatur, Sync-Serialisierung.
- **v0.1.0-rc1–rc44** – Aufbau der Rust-Kernbibliothek, FFI-Bindings und
  Android-App (Special Care, Tagebuch, Zusatzfelder, Etiketten/QR,
  Kachelansicht, Widget, Urlaubsmodus und weitere Funktionen).
