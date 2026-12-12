# Android-App-Template

Diese Dateien sind **Vorlagen**, kein fertiges Gradle-Projekt: hier ist kein
Android SDK / JDK / Gradle installiert, sie konnten nicht kompiliert werden.
Sie zeigen die App-Seite des OAuth-PKCE-Flows und ein Compose-UI auf Basis der
generierten Bindings.

| Datei | Zweck |
|---|---|
| `OAuthFlow.kt` | PKCE-Flow über `oauthBegin` / `oauthExchangeCode` / `oauthRefresh`, Chrome Custom Tabs, `state`-Prüfung |
| `PlantListScreen.kt` | `PlantsViewModel` + Compose-Liste mit „Gießen"-Button |

## Einbinden

1. `mobile/kotlin/src/main/kotlin/de/waterme/WaterMeRepository.kt` und
   `bindings/kotlin/` in das App-Modell kopieren (siehe
   [`../kotlin/README.md`](../kotlin/README.md#nach-android-übertragen)).
2. `OAuthFlow.kt` und `PlantListScreen.kt` nach
   `app/src/main/kotlin/de/waterme/` kopieren.
3. Dependencies: `androidx.browser:browser` (Custom Tabs), Compose BOM,
   `material3`, `lifecycle-viewmodel-ktx`, `kotlinx-coroutines-android`,
   JNA als `@aar`.
4. `libwater_me_ffi.so` nach `app/src/main/jniLibs/<abi>/` (siehe
   [`../README.md`](../README.md#1-native-library-bauen)).

## Deep-Link für OAuth

`AndroidManifest.xml` (Auszug) — `redirectUri` muss exakt registriert sein:

```xml
<uses-permission android:name="android.permission.INTERNET" />
<activity android:name=".MainActivity" android:exported="true">
    <intent-filter>
        <action android:name="android.intent.action.VIEW" />
        <category android:name="android.intent.category.DEFAULT" />
        <category android:name="android.intent.category.BROWSABLE" />
        <data android:scheme="de.waterme" android:host="oauth2redirect" />
    </intent-filter>
</activity>
```

In `MainActivity.onCreate` bzw. `onNewIntent`:

```kotlin
intent?.data?.let { uri ->
    lifecycleScope.launch {
        val token = oauthFlow.handleRedirect(uri)
        tokenStore.save(token)   // EncryptedSharedPreferences / Keystore
    }
}
```

## Client-IDs & Scopes

| Provider | `provider`-String | Redirect-URI-Beispiel |
|---|---|---|
| Google Drive | `google-drive` | `de.waterme:/oauth2redirect` (oder HTTP-Scheme für Web-Client) |
| Dropbox | `dropbox` | muss in der Dropbox-App-Konsole eingetragen sein |
| OneDrive | `onedrive` | `msauth://…` bzw. registrierte Redirect-URI |

Scopes stehen in `crates/water-me-oauth/src/lib.rs`. Es werden **Public
Clients ohne Client Secret** verwendet (PKCE).

## Hintergrund-Sync & Notifications

`WorkManager` mit `PeriodicWorkRequest` (z.B. alle 6 h, nur bei `NetworkType.CONNECTED`),
im Worker `repo.sync(provider, tokenStore.accessToken())` auf `Dispatchers.IO`.
Vorher abgelaufene Tokens per `oauthRefresh` erneuern. Bei `repo.due().length() > 0`
eine Notification über `NotificationManagerCompat` (Permission `POST_NOTIFICATIONS`
ab Android 13 zur Laufzeit anfordern).

## Status

Noch **nicht** enthalten: fertiges Gradle-Projekt, Token-Store-Implementierung,
Notifications-Code, Konflikt-UI. Rust-/FFI-Seite ist dagegen vollständig
implementiert und getestet.
