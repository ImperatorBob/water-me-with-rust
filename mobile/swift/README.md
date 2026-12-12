# Swift / iOS Beispiel

`Sources/WaterMeExample/` enthält Vorlagen für die App-Integration:

| Datei | Zweck |
|---|---|
| `main.swift` | Konsolen-Beispiel für die Fassade |
| `OAuthFlow.swift` | OAuth 2.0 PKCE über `ASWebAuthenticationSession` + FFI |
| `PlantListView.swift` | SwiftUI-Liste mit `WaterMeStore` (ObservableObject) |

Es ist ein **Template**, kein Xcode-Projekt — die Integration geschieht in der
eigenen App. Nicht kompiliert (hier kein Xcode/Swift vorhanden).

## Benötigte Dateien

| Datei | Wohin |
|---|---|
| `bindings/swift/water_me_ffi.swift` | Zum App-Target hinzufügen |
| `bindings/swift/water_me_ffiFFI.h` | Bridging-Header / XCFramework-Headers |
| `bindings/swift/water_me_ffiFFI.modulemap` | Modul `water_me_ffiFFI` |
| `libwater_me_ffi.a` (bzw. XCFramework) | Link Binary With Libraries |

Die generierte Swift-Datei macht:

```swift
#if canImport(water_me_ffiFFI)
import water_me_ffiFFI
#endif
```

→ das Modul aus dem Modulemap muss sichtbar sein (`SWIFT_INCLUDE_PATHS`
bzw. Header Search Paths auf `bindings/swift` setzen).

## Native Library bauen

```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
cargo build -p water-me-ffi --release --target aarch64-apple-ios
cargo build -p water-me-ffi --release --target aarch64-apple-ios-sim
```

Aus beiden `.a`-Dateien ein XCFramework bauen (Befehl in
[`../README.md`](../README.md#1-native-library-bauen)). Alternativ
[cargo swift](https://github.com/antoniusnaumann/cargo-swift) oder
[uniffi-starter](https://github.com/ianthetechie/uniffi-starter) als
fertiges Gerüst verwenden.

## Swift Package (optional)

Für ein SwiftPM-Target ein `binaryTarget` auf das XCFramework legen:

```swift
// swift-tools-version:5.9
import PackageDescription
let package = Package(
    name: "WaterMe",
    platforms: [.iOS(.v16)],
    products: [.library(name: "WaterMe", targets: ["WaterMe"])],
    targets: [
        .binaryTarget(name: "WaterMeFFI", path: "WaterMeFFI.xcframework"),
        .target(name: "WaterMe", dependencies: ["WaterMeFFI"],
                path: "Sources/WaterMeExample",
                sources: ["water_me_ffi.swift"]),
    ]
)
```

`water_me_ffi.swift` dazu in `Sources/WaterMeExample/` kopieren.

## API & Threading

```swift
let app = try WaterMeApp(dbPath: path)   // throws
let json = try app.plantList(includeArchived: false)
let report = try app.sync(provider: "google-drive", token: accessToken)
```

Fehler: `WaterMeError`. Alle Methoden sind **blocking** → nie vom Main-Thread
aufrufen (`Task.detached`, `DispatchQueue.global`, `BGTaskScheduler`).

## OAuth & Hintergrund

`OAuthFlow.swift` nutzt `oauthBegin` / `oauthExchangeCode` / `oauthRefresh`
aus den generierten Bindings — die Krypto liegt in Rust. Tokens gehören
verschlüsselt in den Keychain (nicht in `UserDefaults`). Für periodischen
Sync `BGTaskScheduler` (`BGAppRefreshTask`) registrieren, bei fälligen
Pflanzen (`app.due()`) eine `UNUserNotificationCenter`-Notification auslösen.

Details: [`../README.md`](../README.md#4-oauth-20-pkce).
