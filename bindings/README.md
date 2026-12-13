# Generierte UniFFI-Bindings (Kotlin / Android)

Diese Datei ist **generiert** und eingecheckt, damit das Android-Projekt sie
direkt verwenden kann, ohne `uniffi-bindgen` ausführen zu müssen.

| Datei | Für |
|---|---|
| `kotlin/uniffi/water_me_ffi/water_me_ffi.kt` | Kotlin/Android (Package `uniffi.water_me_ffi`) |

Generiert aus dem Interface in `crates/water-me-ffi/src/lib.rs` mit UniFFI
0.33 (Proc-Macro-Modus, Library-Mode-Bindgen). **Nicht von Hand editieren** —
Änderungen gehören in den Rust-Crate, danach neu generieren.

## Neu generieren

```powershell
# Windows (PowerShell, im Repo-Root)
./scripts/generate-bindings.ps1
```

```bash
# Linux / macOS
cargo build -p water-me-ffi
LIB=target/debug/libwater_me_ffi.so   # Windows: target/debug/water_me_ffi.dll
cargo run -q -p water-me-ffi --bin uniffi-bindgen -- generate "$LIB" -l kotlin -o bindings/kotlin -n
```

`-n` unterdrückt die automatische Formatierung (`ktfmt` ist nicht zwingend
installiert). Die Bibliothek muss **vorher gebaut** sein, da der Bindgen die
Metadaten aus der kompilierten `cdylib` liest.

## Wichtige Hinweise

- Die Kotlin-Bindings benötigen zur Laufzeit **JNA**
  (`net.java.dev.jna:jna`, auf Android als `@aar`).
- Der gesuchte Native-Library-Name ist `water_me_ffi` → auf Android also
  `libwater_me_ffi.so` unter `jniLibs/<abi>/`.
- Alle exportierten Methoden geben **JSON-Strings** zurück und sind *blocking*:
  in der App immer auf `Dispatchers.IO` aufrufen.
- Neben `WaterMeApp` sind drei OAuth-PKCE-Funktionen exportiert:
  `oauthBegin` / `oauthExchangeCode` / `oauthRefresh`.
- Fehler kommen als `WaterMeException`.
