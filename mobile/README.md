# Mobile-Bindings (Android / iOS)

`crates/water-me-ffi` ist die UniFFI-Fassade über `water-me-core`. Sie stellt
**ein** Objekt `WaterMeApp` bereit; alle Methoden geben JSON-Strings zurück und
sind blocking. Die generierten Bindings liegen unter [`../bindings/`](../bindings/README.md),
Beispielcode in `kotlin/` und `swift/`.

## 1. Native Library bauen

Der Crate erzeugt `lib`, `cdylib` und `staticlib`
(`target/<profile>/{libwater_me_ffi.so|libwater_me_ffi.dylib|water_me_ffi.dll|libwater_me_ffi.a}`).

### Android (empfohlen: `cargo-ndk`)

```bash
cargo install cargo-ndk
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android

cargo ndk \
  -t arm64-v8a -t armeabi-v7a -t x86_64 \
  -o ../mobile/kotlin/src/main/jniLibs \
  build -p water-me-ffi --release
```

Alternativ die Android-Gradle-Integration mit dem
[Cargo NDK Gradle Plugin](https://github.com/willir/cargo-ndk-android-gradle).
Die `.so`-Dateien müssen als `libwater_me_ffi.so` in `jniLibs/<abi>/` liegen —
genau diesen Namen sucht JNA.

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
`jniLibs/`. Siehe [`kotlin/README.md`](kotlin/README.md).

**Swift/iOS:** `water_me_ffi.swift` + `water_me_ffiFFI.h` +
`water_me_ffiFFI.modulemap` (bzw. das XCFramework) zum Target hinzufügen.
Siehe [`swift/README.md`](swift/README.md).

## 4. OAuth-Token zur Laufzeit injizieren

Die Fassade nimmt den Token als Parameter entgegen — **nichts wird gespeichert**:

```kotlin
repo.sync(provider = "google-drive", token = accessToken)
```

```swift
try app.sync(provider: "google-drive", token: accessToken)
```

Der PKCE-Flow selbst (Google/Dropbox/Microsoft) liegt in der App; empfohlene
Scopes stehen in der [README](../README.md#authentifizierung). Für lokale
Backups `provider = "local"` und `token = null` verwenden.

## 5. Threading

Alle Aufrufe (SQLite, HTTP-Sync) blockieren. Auf Android `Dispatchers.IO` /
`WorkManager`, auf iOS `Task.detached` / `BGTaskScheduler` verwenden — nie den
Main-Thread.

## Status

Die Fassade und beide Bindings sind **generiert und getestet** (Rust-Unit-Tests
in `crates/water-me-ffi`). Die Beispiel-App-Projekte sind **Templates** — sie
zeigen die Integration, enthalten aber noch kein UI, keine Notifications und
keinen OAuth-Flow.
