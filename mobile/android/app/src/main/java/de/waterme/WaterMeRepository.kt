package de.waterme

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import uniffi.water_me_ffi.NewPlant
import uniffi.water_me_ffi.PlantChanges
import uniffi.water_me_ffi.WaterMeApp
import uniffi.water_me_ffi.WateringDraft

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
                    location = null,
                    airConditioned = null,
                    light = null,
                    heatedInWinter = null,
                    photoFocusX = null,
                    photoFocusY = null,
                    potSizeCm = null,
                    potHeightCm = null,
                    potMaterial = null,
                    drainage = null,
                    substrate = null,
                    locationDetail = null,
                    barcode = null,
                    price = null,
                    acquiredOn = null,
                    tags = null,
                    notes = null,
                )
            )
        )
    }

    suspend fun due(): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.due()) }

    suspend fun water(needle: String, amountMl: UInt? = null, notes: String? = null): JSONObject =
        withContext(Dispatchers.IO) {
            JSONObject(app.water(needle, amountMl, notes))
        }

    suspend fun speciesCatalog(): JSONArray =
        withContext(Dispatchers.IO) { JSONArray(app.speciesList()) }

    suspend fun stats(): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.stats()) }

    // --- Optional collection fields, stats and CSV export (#20) ------------

    /** Device-local switch for exact location, barcode, price, tags, notes. */
    suspend fun configureExtraFields(enabled: Boolean): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.configureExtraFields(enabled)) }

    /** Collection statistics; read-only and purely local. */
    suspend fun collectionStats(): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.collectionStats()) }

    /** Spreadsheet-friendly CSV of all active plants (UTF-8 BOM, ';', CRLF). */
    suspend fun exportPlantsCsv(): String =
        withContext(Dispatchers.IO) { app.exportPlantsCsv() }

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

    suspend fun speciesCatalog(
        country: String,
        month: Int,
        location: String? = null,
        airConditioned: Boolean? = null,
        light: String? = null,
        heatedInWinter: Boolean? = null,
    ): JSONArray = withContext(Dispatchers.IO) {
        JSONArray(
            app.speciesCatalog(
                country, month.toUInt(), location, airConditioned, light, heatedInWinter
            )
        )
    }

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
        lastFertilizedAt: String? = null,
        location: String? = null,
        airConditioned: Boolean? = null,
        light: String? = null,
        heatedInWinter: Boolean? = null,
        photoFocusX: Double? = null,
        photoFocusY: Double? = null,
        potSizeCm: UInt? = null,
        potHeightCm: UInt? = null,
        potMaterial: String? = null,
        drainage: Boolean? = null,
        substrate: String? = null,
        locationDetail: String? = null,
        barcode: String? = null,
        price: Double? = null,
        acquiredOn: String? = null,
        tags: String? = null,
        notes: String? = null,
    ): JSONObject = withContext(Dispatchers.IO) {
        JSONObject(
            app.plantAdd(
                NewPlant(
                    name = name,
                    species = speciesKey,
                    room = room,
                    intervalDays = intervalDays,
                    amountMl = amountMl,
                    fertilizerIntervalDays = fertilizerDays,
                    photoPath = photoPath,
                    careNotes = careNotes,
                    lastWateredAt = lastWateredAt,
                    lastFertilizedAt = lastFertilizedAt,
                    location = location,
                    airConditioned = airConditioned,
                    light = light,
                    heatedInWinter = heatedInWinter,
                    photoFocusX = photoFocusX,
                    photoFocusY = photoFocusY,
                    potSizeCm = potSizeCm,
                    potHeightCm = potHeightCm,
                    potMaterial = potMaterial,
                    drainage = drainage,
                    substrate = substrate,
                    locationDetail = locationDetail,
                    barcode = barcode,
                    price = price,
                    acquiredOn = acquiredOn,
                    tags = tags,
                    notes = notes,
                )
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
        location: String? = null,
        airConditioned: Boolean? = null,
        light: String? = null,
        heatedInWinter: Boolean? = null,
        photoFocusX: Double? = null,
        photoFocusY: Double? = null,
        potSizeCm: UInt? = null,
        potHeightCm: UInt? = null,
        potMaterial: String? = null,
        drainage: Boolean? = null,
        substrate: String? = null,
        locationDetail: String? = null,
        barcode: String? = null,
        price: Double? = null,
        acquiredOn: String? = null,
        tags: String? = null,
        notes: String? = null,
    ): JSONObject = withContext(Dispatchers.IO) {
        JSONObject(
            app.plantUpdate(
                needle,
                PlantChanges(
                    name = name,
                    room = room,
                    intervalDays = intervalDays,
                    amountMl = amountMl,
                    fertilizerIntervalDays = fertilizerDays,
                    photoPath = photoPath,
                    careNotes = careNotes,
                    location = location,
                    airConditioned = airConditioned,
                    light = light,
                    heatedInWinter = heatedInWinter,
                    photoFocusX = photoFocusX,
                    photoFocusY = photoFocusY,
                    potSizeCm = potSizeCm,
                    potHeightCm = potHeightCm,
                    potMaterial = potMaterial,
                    drainage = drainage,
                    substrate = substrate,
                    locationDetail = locationDetail,
                    barcode = barcode,
                    price = price,
                    acquiredOn = acquiredOn,
                    tags = tags,
                    notes = notes,
                )
            )
        )
    }

    /**
     * Live watering recommendation from a draft (species + pot/substrate data);
     * amount, method, waterlogging risk and localized hints.
     */
    suspend fun wateringAdvice(
        species: String?,
        amountMl: UInt,
        potDiameterCm: UInt?,
        potHeightCm: UInt?,
        potMaterial: String?,
        drainage: Boolean?,
        substrate: String?,
    ): JSONObject = withContext(Dispatchers.IO) {
        JSONObject(
            app.wateringAdvice(
                WateringDraft(
                    species = species,
                    amountMl = amountMl,
                    potDiameterCm = potDiameterCm,
                    potHeightCm = potHeightCm,
                    potMaterial = potMaterial,
                    drainage = drainage,
                    substrate = substrate,
                )
            )
        )
    }

    /** Soft delete (archive): the plant leaves the list but stays in backups. */
    suspend fun removePlant(needle: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantRemove(needle)) }

    /**
     * Move a plant between indoor, seasonal outdoor and year-round outdoor.
     * Returns `{ plant, warning }`; the warning is null for safe combinations.
     */
    suspend fun configurePlantLocation(
        needle: String,
        location: String,
        airConditioned: Boolean? = null,
    ): JSONObject = withContext(Dispatchers.IO) {
        JSONObject(app.configurePlantLocation(needle, location, airConditioned))
    }

    /** Air conditioning is a room property of one plant, not a global setting. */
    suspend fun configurePlantAirConditioning(needle: String, enabled: Boolean): JSONObject =
        withContext(Dispatchers.IO) {
            JSONObject(app.configurePlantAirConditioning(needle, enabled))
        }

    /**
     * "Heated in winter": dry heating air shortens the winter interval. Applies
     * to indoor plants and to seasonal outdoor plants (winter is spent inside).
     */
    suspend fun configurePlantHeating(needle: String, enabled: Boolean): JSONObject =
        withContext(Dispatchers.IO) {
            JSONObject(app.configurePlantHeating(needle, enabled))
        }

    /**
     * Light level of the plant (low / indirect / bright / direct). Indoors it
     * is care information; outdoors it changes how fast the pot dries out.
     */
    suspend fun configurePlantLight(needle: String, light: String): JSONObject =
        withContext(Dispatchers.IO) {
            JSONObject(app.configurePlantLight(needle, light))
        }

    /**
     * USDA hardiness zone (3-12) for countries whose climate varies too much
     * for a single value (US, CA, AU, CN, RU).
     */
    suspend fun configureUsdaZone(zone: Int?): JSONObject =
        withContext(Dispatchers.IO) {
            JSONObject(app.configureUsdaZone(zone?.toUByte()))
        }

    /**
     * Vacation / care pause: `until` is the return date (YYYY-MM-DD) or null
     * to end the pause. While active nothing is due and reminders stay quiet;
     * on the return date overdue plants appear bundled.
     */
    suspend fun configureCarePause(until: String?): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.configureCarePause(until)) }

    /** Frost warnings for plants that stay outside all year. */
    suspend fun plantWarnings(): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantWarnings()) }

    /** Record a fertilizing date as an append-only event (add or edit). */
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

    suspend fun fertilize(needle: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.fertilize(needle, null)) }

    // --- Plant diary (#15) -------------------------------------------------

    /** Device-local switch for the plant diary (default off). */
    suspend fun configureDiary(enabled: Boolean): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.configureDiary(enabled)) }

    /** Timeline entries from the plant's perspective plus its photo gallery. */
    suspend fun plantDiary(needle: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantDiary(needle)) }

    /** Add one diary photo (compressed by PhotoStore before calling). */
    suspend fun addDiaryPhoto(needle: String, path: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantDiaryAddPhoto(needle, path)) }

    /** Delete a photo; `"profile"` deletes the current profile photo. */
    suspend fun removeDiaryPhoto(needle: String, photoId: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantDiaryRemovePhoto(needle, photoId)) }

    /** Promote one diary photo to be the plant's profile photo. */
    suspend fun setDiaryProfilePhoto(needle: String, photoId: String): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantDiarySetProfilePhoto(needle, photoId)) }

    // --- Special Care ------------------------------------------------------

    /** Device switch: false = watering-only (Special Care never appears). */
    suspend fun configureSpecialCare(enabled: Boolean): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.configureSpecialCare(enabled)) }

    /** All currently due special-care tasks across active plants. */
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

    /**
     * Postpone the next watering by 1-10 days without watering ("the soil is
     * still wet"). The Rust side rejects values outside that window.
     */
    suspend fun snooze(needle: String, days: Int): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.plantSnooze(needle, days.toUInt())) }

    suspend fun backupExport(): String =
        withContext(Dispatchers.IO) { app.backupExport() }

    /** Offline symptom guide in the language set with `configureLanguage`. */
    suspend fun symptomGuide(): JSONObject =
        withContext(Dispatchers.IO) { JSONObject(app.symptomGuide()) }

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
