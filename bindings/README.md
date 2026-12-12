# Generierte UniFFI-Bindings

Diese Dateien sind **generiert** und eingecheckt, damit Android/iOS-Projekte sie
direkt verwenden können, ohne `uniffi-bindgen` ausführen zu müssen.

| Datei | Für |
|---|---|
| `kotlin/uniffi/water_me_ffi/water_me_ffi.kt` | Kotlin/Android (Package `uniffi.water_me_ffi`) |
| `swift/water_me_ffi.swift` | Swift/iOS |
| `swift/water_me_ffiFFI.h` + `water_me_ffiFFI.modulemap` | C-Header/Modul für Swift |

Generiert aus dem Interface in `crates/water-me-ffi/src/lib.rs` mit
UniFFI 0.33 (Proc-Macro-Modus, Library-Mode-Bindgen). **Nicht von Hand
editieren** — Änderungen gehören in den Rust-Crate, danach neu generieren.

## Neu generieren

```powershell
# Windows (PowerShell, im Repo-Root)
./scripts/generate-bindings.ps1
```

```bash
# macOS / Linux
cargo build -p water-me-ffi
LIB=target/debug/libwater_me_ffi.so   # macOS: .dylib
cargo run -q -p water-me-ffi --bin uniffi-bindgen -- generate "$LIB" -l kotlin -o bindings/kotlin -n
cargo run -q -p water-me-ffi --bin uniffi-bindgen -- generate "$LIB" -l swift  -o bindings/swift  -n
```

`-n` unterdrückt die automatische Formatierung (`ktfmt`/`swiftformat` sind
nicht zwingend installiert). Die Bibliothek muss **vorher gebaut** sein, da
der Bindgen die Metadaten aus der kompilierten `cdylib` liest.

## Wichtige Hinweise

- Die Kotlin-Bindings benötigen zur Laufzeit **JNA**
  (`net.java.dev.jna:jna`, auf Android als `@aar`).
- Der gesuchte Native-Library-Name ist `water_me_ffi` → auf Android also
  `libwater_me_ffi.so` unter `jniLibs/<abi>/`.
- Alle exportierten Methoden geben **JSON-Strings** zurück und sind *blocking*:
  in der App immer auf einem Hintergrund-Thread / `Dispatchers.IO` aufrufen.
- Neben `WaterMeApp` sind drei OAuth-PKCE-Funktionen exportiert:
  `oauthBegin` / `oauthExchangeCode` / `oauthRefresh`
  (Kotlin: `oauthBegin` etc., Swift: `oauthBegin(provider:clientId:redirectUri:)`).
- Fehler kommen als `WaterMeException` (Kotlin) bzw. `WaterMeError` (Swift).
