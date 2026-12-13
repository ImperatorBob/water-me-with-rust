package de.waterme

import android.content.Context

/** Locale-derived settings — no location or runtime permission needed. */

/** ISO 3166-1 alpha-2 from the device locale (climate calculation). */
fun deviceCountry(context: Context): String =
    context.resources.configuration.locales[0].country.ifBlank { "DE" }

/**
 * ISO 639-1 language code for the Rust catalogue. On Android 13+ this is
 * the per-app language from system settings (see `res/xml/locales_config.xml`).
 */
fun deviceLanguage(context: Context): String =
    context.resources.configuration.locales[0].language.ifBlank { "de" }

/** 1-12 from the system clock. */
fun currentMonth(): Int = java.util.Calendar.getInstance()
    .get(java.util.Calendar.MONTH) + 1
