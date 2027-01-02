plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

// Never commit real OAuth credentials. Supply them via
//   ./gradlew assembleDebug -PWATER_ME_GOOGLE_CLIENT_ID=...
// or the WATER_ME_GOOGLE_CLIENT_ID environment variable.
val oauthClientId: String =
    (findProperty("WATER_ME_GOOGLE_CLIENT_ID") as? String)
        ?: System.getenv("WATER_ME_GOOGLE_CLIENT_ID")
        ?: "REPLACE_WITH_GOOGLE_CLIENT_ID"

// Release signing is opt-in; never commit a keystore or its passwords.
fun secret(name: String): String? =
    (findProperty(name) as? String) ?: System.getenv(name)

val releaseKeystore = secret("WATER_ME_KEYSTORE")
val releaseStorePassword = secret("WATER_ME_KEYSTORE_PASSWORD")
val releaseKeyAlias = secret("WATER_ME_KEY_ALIAS")
val releaseKeyPassword = secret("WATER_ME_KEY_PASSWORD")
val releaseSigningReady = listOf(
    releaseKeystore, releaseStorePassword, releaseKeyAlias, releaseKeyPassword
).all { !it.isNullOrBlank() }

android {
    namespace = "de.waterme"
    compileSdk = 36

    defaultConfig {
        applicationId = "de.waterme"
        minSdk = 26
        targetSdk = 36
        // Release versioning: SemVer, versionCode = major * 10000 + minor * 100 + patch.
        versionCode = 10000
        versionName = "1.0.0"

        val escapedClientId = oauthClientId
            .replace("\\", "\\\\")
            .replace("\"", "\\\"")
        buildConfigField("String", "OAUTH_CLIENT_ID_GOOGLE", "\"$escapedClientId\"")
    }

    signingConfigs {
        if (releaseSigningReady) {
            create("release") {
                storeFile = file(releaseKeystore!!)
                storePassword = releaseStorePassword
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPassword
            }
        }
    }

    buildTypes {
        getByName("release") {
            isMinifyEnabled = false
            if (releaseSigningReady) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    sourceSets {
        getByName("main") {
            // Generated UniFFI Kotlin bindings live at the repository root.
            java.srcDir(rootProject.file("../../bindings/kotlin"))
        }
    }
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2024.12.01")
    implementation(composeBom)

    implementation("androidx.core:core-ktx:1.15.0")
    implementation("androidx.activity:activity-compose:1.9.3")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.8.7")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.ui:ui-tooling-preview")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.work:work-runtime-ktx:2.10.0")
    implementation("androidx.browser:browser:1.8.0")
    // QR generation for printable QR plant labels (#20); pure Java, no
    // network or camera permission required.
    implementation("com.google.zxing:core:3.5.3")
    implementation("androidx.security:security-crypto:1.1.0-alpha06")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.9.0")

    // UniFFI generated bindings use JNA to load libwater_me_ffi.so.
    // JNA 5.17 bundles a libffi with an AArch64 argument-slab bug (fixed
    // upstream in libffi 3.7.1, not yet in JNA 5.19.1): every FFI method must
    // stay within six RustBuffer arguments — wide inputs go into a record
    // (NewPlant / PlantChanges), guarded by ffi_shims_stay_within_eight_arguments.
    implementation("net.java.dev.jna:jna:5.17.0@aar")

    debugImplementation("androidx.compose.ui:ui-tooling")

    // JVM unit tests (src/test); org.json is only a stub in android.jar.
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20240303")
}
