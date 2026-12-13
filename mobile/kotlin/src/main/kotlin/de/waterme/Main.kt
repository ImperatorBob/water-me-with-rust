package de.waterme

import kotlinx.coroutines.runBlocking

/**
 * Desktop smoke test for the JVM demo. Run with:
 *   ./gradlew run -Djava.library.path=<repo>/target/debug
 * (or set JNA's `jna.library.path`).
 */
fun main() = runBlocking {
    val repo = WaterMeRepository("water-me-mobile.db")
    repo.use {
        it.configureLanguage(java.util.Locale.getDefault().language)
        println("Water Me core: ${it.version()}")
        println("Providers: ${it.cloudProviders()}")
        println("Species: ${it.speciesCatalog().length()} Einträge")
        println("Stats: ${it.stats()}")
        println("Sync (local): ${it.sync(provider = "local")}")
    }
}
