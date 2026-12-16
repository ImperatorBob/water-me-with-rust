package de.waterme

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import uniffi.water_me_ffi.WaterMeApp

/**
 * Thin wrapper around the generated UniFFI bindings.
 *
 * Every call is blocking on the Rust side, hence [Dispatchers.IO].
 * The repository owns the native handle and must be closed when finished.
 */
class WaterMeRepository(dbPath: String) : AutoCloseable {

    private val app = WaterMeApp(dbPath)

    fun version(): String = app.version()

    suspend fun plants(includeArchived: Boolean = false): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.plantList(includeArchived)) }

    suspend fun addPlant(
        name: String,
        species: String? = null,
        room: String? = null,
        intervalDays: UInt? = null,
        amountMl: UInt? = null,
    ): JSONObject = withContext(Dispatchers.IO) {
        JSONObject(
            app.plantAdd(name, species, room, intervalDays, amountMl, null, null, null, null)
        )
    }

    suspend fun due(): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.due()) }

    suspend fun water(name: String, amountMl: UInt? = null, notes: String? = null): JSONObject =
        withContext(Dispatchers.IO) {
            JSONObject(app.water(name, amountMl, notes))
        }

    suspend fun speciesCatalog(): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.speciesList()) }

    suspend fun stats(): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.stats()) }

    // --- Researched species catalogue --------------------------------------

    /**
     * Set the UI language for catalogue text (de, en, fr, es, zh, tl/fil).
     * Pure setter with no DB I/O, so [MainActivity] can call it synchronously
     * before rendering.
     */
    fun configureLanguage(language: String): JSONObject =
        JSONObject(app.configureLanguage(language))

    suspend fun configureClimate(country: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.configureClimate(country)) }

    /** Monatliche Neuberechnung nach Monats-/Landeswechsel. */
    suspend fun refreshSchedules(): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.refreshSchedules()) }

    suspend fun speciesCatalog(country: String, month: Int): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.speciesCatalog(country, month.toUInt())) }

    suspend fun speciesSuggest(query: String): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.speciesSuggest(query)) }

    suspend fun addPlant(
        name: String,
        speciesKey: String?,
        room: String?,
        intervalDays: UInt?,
        amountMl: UInt?,
        fertilizerDays: UInt?,
        photoPath: String?,
        careNotes: String?,
        lastWateredAt: String? = null,
    ): JSONObject = withContext(Dispatchers.IO) {
        JSONObject(
            app.plantAdd(
                name, speciesKey, room, intervalDays, amountMl,
                fertilizerDays, photoPath, careNotes, lastWateredAt,
            )
        )
    }

    suspend fun updatePlant(
        needle: String,
        name: String? = null,
        room: String? = null,
        intervalDays: UInt? = null,
        amountMl: UInt? = null,
        fertilizerDays: UInt? = null,
        photoPath: String? = null,
        careNotes: String? = null,
    ): JSONObject = withContext(Dispatchers.IO) {
        JSONObject(
            app.plantUpdate(
                needle, name, room, intervalDays, amountMl,
                fertilizerDays, photoPath, careNotes,
            )
        )
    }

    /** Soft delete (archive): the plant leaves the list but stays in backups. */
    suspend fun removePlant(needle: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantRemove(needle)) }

    suspend fun configureAirConditioning(enabled: Boolean): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.configureAirConditioning(enabled)) }

    /** Seed an initial "last fertilized" date for a just-created plant. */
    suspend fun seedFertilization(needle: String, date: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantSeedFertilization(needle, date)) }

    /** Correct the last watering date of an existing plant (append-only event). */
    suspend fun recordWateringAt(needle: String, date: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantRecordWateringAt(needle, date)) }

    /** Due date + overdue days per plant (for red highlighting and sorting). */
    suspend fun plantSchedule(): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.plantSchedule()) }

    /**
     * Proposals to adjust a plant's cycle because the last three waterings
     * drifted in the same direction. Declined values are already filtered out.
     */
    suspend fun trends(): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.plantTrends()) }

    /** Accept a proposal; the Rust side recomputes and applies the interval. */
    suspend fun applyTrend(needle: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantApplyTrend(needle)) }

    /** Decline a proposal for this exact value so it does not pop up again. */
    suspend fun dismissTrend(needle: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantDismissTrend(needle)) }

    suspend fun fertilize(name: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.fertilize(name, null)) }

    /**
     * Postpone the next watering by 1-10 days without watering ("the soil is
     * still wet"). The Rust side rejects values outside that window.
     */
    suspend fun snooze(needle: String, days: Int): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantSnooze(needle, days.toUInt())) }

    suspend fun backupExport(): String =
        withContext(Dispatchers.IO) { app.backupExport() }

    /** Merge a BackupBundle JSON into the local store; returns the merge report. */
    suspend fun backupImport(bundleJson: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.backupImport(bundleJson)) }

    suspend fun cloudProviders(): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.cloudProviders()) }

    /** `token` comes from the platform OAuth flow; null for local-folder sync. */
    suspend fun sync(provider: String, token: String? = null): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.sync(provider, token)) }

    suspend fun restore(provider: String, token: String? = null): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.cloudRestore(provider, token)) }

    /** Seed example plants (idempotent) — useful for a first app start. */
    suspend fun demo(): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.demo()) }

    override fun close() = app.close()
}
