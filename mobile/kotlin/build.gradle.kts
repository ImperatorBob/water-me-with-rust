plugins {
    kotlin("jvm") version "2.1.0"
    application
}

repositories {
    mavenCentral()
}

dependencies {
    // Runtime dependency of the generated Kotlin bindings.
    implementation("net.java.dev.jna:jna:5.17.0")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-core:1.10.1")
    implementation("org.json:json:20240303")
}

kotlin {
    sourceSets.main {
        // Generated bindings live at the repository root.
        kotlin.srcDir("../../bindings/kotlin")
    }
}

application {
    mainClass.set("de.waterme.MainKt")
}
