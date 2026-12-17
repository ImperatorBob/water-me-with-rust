package de.waterme

import android.content.Context
import org.json.JSONObject
import java.text.DateFormat
import java.time.Instant
import java.time.LocalDate
import java.time.OffsetDateTime
import java.time.ZoneId
import java.util.Date

/** Format an ISO date (`YYYY-MM-DD`) or RFC 3339 timestamp for display. */
fun formatDateValue(context: Context, value: String?): String? {
    if (value.isNullOrBlank()) return null
    val instant = runCatching {
        LocalDate.parse(value).atStartOfDay(ZoneId.systemDefault()).toInstant()
    }.getOrNull() ?: runCatching {
        OffsetDateTime.parse(value).toInstant()
    }.recoverCatching {
        Instant.parse(value)
    }.getOrNull() ?: return null
    val locale = context.resources.configuration.locales[0]
    return DateFormat.getDateInstance(DateFormat.MEDIUM, locale).format(Date.from(instant))
}

/**
 * Plain-text care guide for a plant sitter: every active plant with room,
 * location, watering interval/amount and next due date. The numbers come from
 * the Rust schedule, only the labels are localized here.
 */
suspend fun buildPlantSitterGuide(context: Context, repo: WaterMeRepository): String {
    val plants = repo.plants()
    val scheduleArray = repo.plantSchedule()
    val stats = repo.stats()

    val scheduleById = HashMap<String, JSONObject>()
    for (i in 0 until scheduleArray.length()) {
        val entry = scheduleArray.optJSONObject(i) ?: continue
        scheduleById[entry.optString("id")] = entry
    }
    val pauseUntil = if (stats.has("care_pause_until") && !stats.isNull("care_pause_until")) {
        stats.optString("care_pause_until").takeIf { it.isNotBlank() }
    } else {
        null
    }

    val locale = context.resources.configuration.locales[0]
    val sb = StringBuilder()
    sb.appendLine(context.getString(R.string.sitter_title))
    val today = DateFormat.getDateInstance(DateFormat.MEDIUM, locale).format(Date())
    sb.appendLine(context.getString(R.string.sitter_generated, today))
    if (!pauseUntil.isNullOrBlank()) {
        val formatted = formatDateValue(context, pauseUntil) ?: pauseUntil
        sb.appendLine(context.getString(R.string.sitter_pause_note, formatted))
    }

    if (plants.length() == 0) {
        sb.appendLine()
        sb.appendLine(context.getString(R.string.sitter_no_plants))
        return sb.toString()
    }

    val sorted = (0 until plants.length())
        .mapNotNull { plants.optJSONObject(it) }
        .sortedBy { it.optString("name").lowercase(locale) }

    for (plant in sorted) {
        val id = plant.optString("id")
        val name = plant.optString("name").ifBlank { "?" }
        val room = plant.optString("room").trim()
        val locationLabel = when (plant.optString("location", "indoor")) {
            "outdoor_seasonal" -> context.getString(R.string.location_seasonal)
            "outdoor_year_round" -> context.getString(R.string.location_year_round)
            else -> context.getString(R.string.location_indoor)
        }
        val schedule = scheduleById[id]
        val plantSchedule = plant.optJSONObject("schedule")
        val days = (schedule?.optInt("effective_days", 0) ?: 0).takeIf { it > 0 }
            ?: plantSchedule?.optInt("interval_days", 0)
            ?: 0
        val amount = plantSchedule?.optInt("amount_ml", 0) ?: 0
        val due = formatDateValue(context, schedule?.optString("due_at"))
        val feedDays = plant.optInt("fertilizer_interval_days", 0)
        val notes = plant.optString("care_notes").trim()

        sb.appendLine()
        sb.appendLine(name)
        if (room.isNotEmpty()) {
            sb.appendLine("  ${context.getString(R.string.label_room)}: $room")
        }
        sb.appendLine("  ${context.getString(R.string.label_location)}: $locationLabel")
        if (days > 0) {
            sb.appendLine("  " + context.getString(R.string.sitter_interval, days, amount))
        }
        if (!due.isNullOrBlank()) {
            sb.appendLine("  " + context.getString(R.string.sitter_due, due))
        }
        if (feedDays > 0) {
            sb.appendLine("  " + context.getString(R.string.sitter_fertilize, feedDays))
        }
        if (notes.isNotEmpty()) {
            sb.appendLine("  ${context.getString(R.string.label_care_notes)}: $notes")
        }
    }
    return sb.toString().trimEnd() + "\n"
}
