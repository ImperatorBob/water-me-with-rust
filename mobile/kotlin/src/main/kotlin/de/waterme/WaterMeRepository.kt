package de.waterme

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import uniffi.water_me_ffi.NewPlant
import uniffi.water_me_ffi.WaterMeApp

/**
 * Thin, platform-neutral Kotlin wrapper around the UniFFI facade.
 *
 * Every method is blocking on the Rust side, hence `Dispatchers.IO`.
 * The same wrapper works on Android (JNA `@aar`) and on the JVM demo.
 */
class WaterMeRepository(dbPath: String) : AutoCloseable {

    private val app = WaterMeApp(dbPath)

    fun version(): String = app.version()

    /** Set the UI language for catalogue text (de, en, fr, es, zh, tl/fil). */
    fun configureLanguage(language: String): JSONObject =
        JSONObject(app.configureLanguage(language))

    suspend fun plants(includeArchived: Boolean = false): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.plantList(includeArchived)) }

    suspend fun addPlant(
        name: String,
        species: String? = null,
        room: String? = null,
        intervalDays: UInt? = null,
        amountMl: UInt? = null,
        location: String? = null,
        airConditioned: Boolean? = null,
        light: String? = null,
        heatedInWinter: Boolean? = null,
        photoFocusX: Double? = null,
        photoFocusY: Double? = null,
    ): JSONObject = withContext(Dispatchers.IO) {
        JSONObject(
            app.plantAdd(
                NewPlant(
                    name = name,
                    species = species,
                    room = room,
                    intervalDays = intervalDays,
                    amountMl = amountMl,
                    fertilizerIntervalDays = null,
                    photoPath = null,
                    careNotes = null,
                    lastWateredAt = null,
                    lastFertilizedAt = null,
                    location = location,
                    airConditioned = airConditioned,
                    light = light,
                    heatedInWinter = heatedInWinter,
                    photoFocusX = photoFocusX,
                    photoFocusY = photoFocusY,
                )
            )
        )
    }

    suspend fun due(): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.due()) }

    suspend fun water(needle: String, amountMl: UInt? = null, notes: String? = null): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.water(needle, amountMl, notes)) }

    suspend fun speciesCatalog(): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.speciesList()) }

    suspend fun stats(): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.stats()) }

    /** Standort einer Pflanze ändern inkl. Frost-Hinweis für den neuen Ort. */
    suspend fun configurePlantLocation(
        needle: String,
        location: String,
        airConditioned: Boolean? = null,
    ): JSONObject = withContext(Dispatchers.IO) {
        JSONObject(app.configurePlantLocation(needle, location, airConditioned))
    }

    /** Klimatisierung ist eine Eigenschaft der Pflanze, nicht des Haushalts. */
    suspend fun configurePlantAirConditioning(needle: String, enabled: Boolean): JSONObject =
        withContext(Dispatchers.IO) {
            JSONObject(app.configurePlantAirConditioning(needle, enabled))
        }

    /** Im Winter geheizt: trockene Heizungsluft verkürzt das Winterintervall. */
    suspend fun configurePlantHeating(needle: String, enabled: Boolean): JSONObject =
        withContext(Dispatchers.IO) {
            JSONObject(app.configurePlantHeating(needle, enabled))
        }

    /** Licht am Standort (low/indirect/bright/direct); draußen ein Gießfaktor. */
    suspend fun configurePlantLight(needle: String, light: String): JSONObject =
        withContext(Dispatchers.IO) {
            JSONObject(app.configurePlantLight(needle, light))
        }

    /** USDA-Winterhärtezone (3-12) für Länder mit großer Klima-Spreizung. */
    suspend fun configureUsdaZone(zone: Int?): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.configureUsdaZone(zone?.toUByte())) }

    /** Frost-Warnungen für ganzjährig draußen stehende Pflanzen. */
    suspend fun plantWarnings(): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantWarnings()) }

    /** Interval-adjustment proposals (last three waterings drifted). */
    suspend fun trends(): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.plantTrends()) }

    suspend fun applyTrend(needle: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantApplyTrend(needle)) }

    suspend fun dismissTrend(needle: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantDismissTrend(needle)) }

    /** Postpone the next watering by 1-10 days without recording one. */
    suspend fun snooze(needle: String, days: Int): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantSnooze(needle, days.toUInt())) }

    suspend fun configureSpecialCare(enabled: Boolean): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.configureSpecialCare(enabled)) }

    suspend fun specialCareDue(): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.specialCareDue()) }

    suspend fun specialCareComplete(
        needle: String,
        taskId: String,
        notes: String? = null,
    ): JSONObject = withContext(Dispatchers.IO) {
        JSONObject(app.specialCareComplete(needle, taskId, notes))
    }

    suspend fun specialCareSnooze(needle: String, taskId: String, days: Int): JSONObject =
        withContext(Dispatchers.IO) {
            JSONObject(app.specialCareSnooze(needle, taskId, days.toUInt()))
        }

    suspend fun specialCareTasks(needle: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.specialCareTasks(needle)) }

    suspend fun specialCareKinds(): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.specialCareKinds()) }

    suspend fun specialCareAddTask(
        needle: String,
        name: String,
        kind: String,
        intervalDays: Int,
        instructions: String,
    ): JSONObject = withContext(Dispatchers.IO) {
        JSONObject(
            app.specialCareAddTask(needle, name, kind, intervalDays.toUInt(), instructions)
        )
    }

    suspend fun specialCareUpdateTask(
        needle: String,
        taskId: String,
        name: String,
        intervalDays: Int,
        instructions: String,
        enabled: Boolean,
    ): JSONObject = withContext(Dispatchers.IO) {
        JSONObject(
            app.specialCareUpdateTask(
                needle, taskId, name, intervalDays.toUInt(), instructions, enabled
            )
        )
    }

    suspend fun specialCareRemoveTask(needle: String, taskId: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.specialCareRemoveTask(needle, taskId)) }

    suspend fun backupExport(): String =
        withContext(Dispatchers.IO) { app.backupExport() }

    /** Merge a BackupBundle JSON into the local store; returns the merge report. */
    suspend fun backupImport(bundleJson: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.backupImport(bundleJson)) }

    suspend fun cloudProviders(): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.cloudProviders()) }

    /** `token` comes from the platform OAuth flow; null for `local`. */
    suspend fun sync(provider: String, token: String? = null): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.sync(provider, token)) }

    suspend fun restore(provider: String, token: String? = null): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.cloudRestore(provider, token)) }

    override fun close() = app.close()
}
