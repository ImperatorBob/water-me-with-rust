# Mobile-Bindings (Android / iOS)

`crates/water-me-ffi` ist die UniFFI-Fassade über `water-me-core`. Sie stellt
**ein** Objekt `WaterMeApp` sowie OAuth-Hilfsfunktionen bereit; alle Methoden
geben JSON-Strings zurück und sind blocking. Die generierten Bindings liegen
unter [`../bindings/`](../bindings/README.md), Beispielcode in `kotlin/`,
`android/` und `swift/`.

## 1. Native Library bauen

Der Crate erzeugt `lib`, `cdylib` und `staticlib`
(`target/<profile>/{libwater_me_ffi.so|libwater_me_ffi.dylib|water_me_ffi.dll|libwater_me_ffi.a}`).

### Android (projektlokale Toolchain)

Die komplette Toolchain (JDK 17, SDK/NDK r27, Gradle 8.11.1, cargo-ndk,
Rust-Targets) liegt gitignoriert in `.android-tools/` — siehe
[`../README.md`](../README.md#android-toolchain-projektlokal).

```powershell
# einmalig, im Repo-Root
./scripts/setup-android.ps1
. ./scripts/android-env.ps1
./scripts/build-android.ps1                    # alle ABIs
./scripts/build-android.ps1 -Abis arm64-v8a       # oder nur eines
```

Direkt (ohne Skripte) geht äquivalent:

```bash
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 \
  -o mobile/android/app/src/main/jniLibs \
  build -p water-me-ffi --release
```

Alternativ die Android-Gradle-Integration mit dem
[Cargo NDK Gradle Plugin](https://github.com/willir/cargo-ndk-android-gradle).
Die `.so`-Dateien müssen als `libwater_me_ffi.so` in `jniLibs/<abi>/` liegen —
genau diesen Namen sucht JNA. Der arm64-v8a-Build ist verifiziert (6,2 MB).

### iOS

```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
cargo build -p water-me-ffi --release --target aarch64-apple-ios
cargo build -p water-me-ffi --release --target aarch64-apple-ios-sim

# XCFramework aus Device + Simulator bauen (Beispiel, Pfade anpassen):
xcodebuild -create-xcframework \
  -library target/aarch64-apple-ios/release/libwater_me_ffi.a \
  -headers bindings/swift \
  -library target/aarch64-apple-ios-sim/release/libwater_me_ffi.a \
  -headers bindings/swift \
  -output WaterMeFFI.xcframework
```

## 2. Bindings generieren

Siehe [`../bindings/README.md`](../bindings/README.md) bzw.
`scripts/generate-bindings.ps1` / `scripts/generate-bindings.sh`.
Die Dateien sind bereits eingecheckt — nur nach Änderungen am Rust-Interface
nötig.

## 3. Einbinden

**Kotlin/Android:** `bindings/kotlin/` als Source-Dir aufnehmen, JNA als
`implementation("net.java.dev.jna:jna:<version>@aar")`, und die `.so` in
`jniLibs/`. Siehe [`kotlin/README.md`](kotlin/README.md) und
[`android/README.md`](android/README.md).

**Swift/iOS:** `water_me_ffi.swift` + `water_me_ffiFFI.h` +
`water_me_ffiFFI.modulemap` (bzw. das XCFramework) zum Target hinzufügen.
Siehe [`swift/README.md`](swift/README.md).

## 4. OAuth 2.0 PKCE

Krypto und Token-Exchange liegen **in Rust** (`crates/water-me-oauth`, über
FFI exportiert). Die App übernimmt nur den Browser-Teil und den Token-Speicher:

```kotlin
val challenge = JSONObject(oauthBegin("google-drive", clientId, redirectUri))
// auth_url in Chrome Custom Tab öffnen, ?code= aus dem Deep-Link holen,
// state prüfen, dann:
val token = JSONObject(oauthExchangeCode(provider, clientId, redirectUri,
                                        code, challenge.getString("code_verifier")))
repo.sync(provider = "google-drive", token = token.getString("access_token"))
```

```swift
let challenge = try oauthBegin(provider: "google-drive", clientId: id, redirectUri: uri)
// ASWebAuthenticationSession → code → oauthExchangeCode(...)
try app.sync(provider: "google-drive", token: accessToken)
```

Fertige Vorlagen: [`android/OAuthFlow.kt`](android/OAuthFlow.kt) und
[`swift/Sources/WaterMeExample/OAuthFlow.swift`](swift/Sources/WaterMeExample/OAuthFlow.swift).

| FFI-Funktion | Zweck |
|---|---|
| `oauthBegin(provider, clientId, redirectUri)` | `auth_url`, `code_verifier`, `state` |
| `oauthExchangeCode(provider, clientId, redirectUri, code, codeVerifier)` | Code → `OAuthToken` |
| `oauthRefresh(provider, clientId, refreshToken)` | abgelaufenen Token erneuern |

Es werden **Public Clients ohne Client Secret** genutzt (PKCE, S256). Scopes
und Endpunkte: `crates/water-me-oauth/src/lib.rs`. Tokens werden von der
Bibliothek **nicht gespeichert** — verschlüsselt in Keystore/Keychain ablegen.
Für lokale Backups `provider = "local"`, `token = null`.

## 5. Hintergrund-Sync & Notifications

- **Android:** `WorkManager` (periodisch, `NetworkType.CONNECTED`), Worker ruft
  `repo.sync(...)` auf `Dispatchers.IO`; vorher abgelaufene Tokens per
  `oauthRefresh` erneuern. Notification via `NotificationManagerCompat`
  (`POST_NOTIFICATIONS` ab API 33 zur Laufzeit anfordern).
- **iOS:** `BGTaskScheduler` (`BGAppRefreshTask`), Token aus dem Keychain,
  `UNUserNotificationCenter` für fällige Pflanzen.
- Immer `repo.due()` / `app.due()` als Auslöser benutzen.

## 6. Threading

Alle Aufrufe (SQLite, HTTP-Sync, Token-Exchange) blockieren. Auf Android
`Dispatchers.IO` / `WorkManager`, auf iOS `Task.detached` / `BGTaskScheduler`
verwenden — nie den Main-Thread.

## Status

Die Rust-Seite (Core, REST-Provider, OAuth-PKCE, FFI) und beide generierten
Bindings sind **vollständig implementiert und getestet**. Die Beispiel-App-
Projekte unter `android/` und `swift/` sind **Templates**: Compose- und
SwiftUI-Views, OAuth-Flow, Hinweise zu WorkManager/BGTaskScheduler. Sie
enthalten noch kein fertiges Gradle-/Xcode-Projekt, keinen Token-Store und
keinen Notification-Code. Die Android-Toolchain (JDK/SDK/NDK/Gradle) ist
inzwischen projektlokal vorhanden und der Rust-Cross-Build ist verifiziert;
Xcode fehlt hier weiterhin. Die Kotlin-/Swift-Templates selbst sind daher
nach wie vor nicht kompiliert.
