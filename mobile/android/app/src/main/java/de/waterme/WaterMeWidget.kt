package de.waterme

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.util.Log
import android.view.View
import android.widget.RemoteViews
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import org.json.JSONObject
import java.text.DateFormat
import java.time.Instant
import java.time.OffsetDateTime
import java.util.Date
import java.util.Locale

/**
 * Home-screen widget: shows the plants that are due right now. When nothing
 * is due it shows the plant with the earliest upcoming due date instead.
 *
 * The widget reads the same local database as the app and is refreshed by
 * [requestUpdate] after local changes, by [SyncWorker] after a background
 * sync and by the launcher's periodic update (at most every 30 minutes).
 */
class WaterMeWidget : AppWidgetProvider() {

    override fun onUpdate(
        context: Context,
        appWidgetManager: AppWidgetManager,
        appWidgetIds: IntArray,
    ) {
        // goAsync keeps the receiver alive while the database is queried.
        val pendingResult = goAsync()
        CoroutineScope(SupervisorJob() + Dispatchers.IO).launch {
            try {
                updateWidgets(context.applicationContext, appWidgetManager, appWidgetIds)
            } catch (e: Exception) {
                Log.w(TAG, "widget update failed: ${e.message}")
            } finally {
                pendingResult.finish()
            }
        }
    }

    companion object {
        private const val TAG = "WaterMeWidget"

        /** Refresh all placed widgets after the local data changed. */
        fun requestUpdate(context: Context) {
            val manager = AppWidgetManager.getInstance(context)
            val ids = manager.getAppWidgetIds(
                ComponentName(context, WaterMeWidget::class.java)
            )
            if (ids.isEmpty()) return
            CoroutineScope(SupervisorJob() + Dispatchers.IO).launch {
                try {
                    updateWidgets(context.applicationContext, manager, ids)
                } catch (e: Exception) {
                    Log.w(TAG, "widget refresh failed: ${e.message}")
                }
            }
        }

        /**
         * Ask the launcher to pin the widget. Returns false when the launcher
         * does not support the request; the settings then show a hint.
         */
        fun requestPin(context: Context): Boolean {
            val manager = AppWidgetManager.getInstance(context)
            if (!manager.isRequestPinAppWidgetSupported) return false
            val provider = ComponentName(context, WaterMeWidget::class.java)
            return manager.requestPinAppWidget(provider, null, null)
        }

        private data class WidgetState(
            val due: List<String> = emptyList(),
            val nextName: String? = null,
            val nextDueAt: String? = null,
            val specialCareDue: Int = 0,
        )

        private suspend fun updateWidgets(
            context: Context,
            manager: AppWidgetManager,
            ids: IntArray,
        ) {
            val state = readState(context)
            val localized = localizedContext(context)
            ids.forEach { id ->
                manager.updateAppWidget(id, buildViews(context, localized, state))
            }
        }

        private suspend fun readState(context: Context): WidgetState {
            val repo = WaterMeRepository(
                context.filesDir.resolve("water-me.db").absolutePath
            )
            return try {
                val due = repo.due()
                val dueNames = (0 until due.length()).mapNotNull { index ->
                    due.optJSONObject(index)
                        ?.optJSONObject("plant")
                        ?.optString("name")
                        ?.takeIf { it.isNotBlank() }
                }
                val specialCount = runCatching { repo.specialCareDue().length() }.getOrDefault(0)
                if (dueNames.isNotEmpty()) {
                    WidgetState(due = dueNames, specialCareDue = specialCount)
                } else {
                    nextPlant(repo, specialCount)
                }
            } finally {
                repo.close()
            }
        }

        /** Earliest upcoming due date when nothing is due right now. */
        private suspend fun nextPlant(
            repo: WaterMeRepository,
            specialCareDue: Int = 0,
        ): WidgetState {
            val schedule = repo.plantSchedule()
            val plants = repo.plants()
            val names = HashMap<String, String>()
            for (i in 0 until plants.length()) {
                val plant = plants.optJSONObject(i) ?: continue
                names[plant.optString("id")] = plant.optString("name")
            }

            var bestId: String? = null
            var bestAt: String? = null
            var bestInstant: Instant? = null
            for (i in 0 until schedule.length()) {
                val entry: JSONObject = schedule.optJSONObject(i) ?: continue
                val at = entry.optString("due_at")
                val instant = parseInstant(at)
                if (at.isBlank()) continue
                if (bestInstant == null || (instant != null && instant.isBefore(bestInstant))) {
                    bestInstant = instant
                    bestAt = at
                    bestId = entry.optString("id")
                }
            }
            return WidgetState(
                nextName = bestId?.let { names[it] }?.takeIf { it.isNotBlank() },
                nextDueAt = bestAt,
                specialCareDue = specialCareDue,
            )
        }

        private fun buildViews(
            context: Context,
            localized: Context,
            state: WidgetState,
        ): RemoteViews {
            val views = RemoteViews(context.packageName, R.layout.widget_water_me)
            val line1: String
            val line2: String
            val line3: String
            val subtitle: String
            val more: String
            val title: String

            if (state.due.isNotEmpty()) {
                title = localized.getString(R.string.widget_title_due, state.due.size)
                line1 = state.due.getOrNull(0).orEmpty()
                line2 = state.due.getOrNull(1).orEmpty()
                line3 = state.due.getOrNull(2).orEmpty()
                subtitle = if (state.specialCareDue > 0) {
                    localized.getString(
                        R.string.widget_special_care_due, state.specialCareDue
                    )
                } else {
                    ""
                }
                more = if (state.due.size > 3) {
                    localized.getString(R.string.widget_more, state.due.size - 3)
                } else {
                    ""
                }
            } else if (!state.nextName.isNullOrBlank()) {
                title = localized.getString(R.string.widget_title_next)
                line1 = state.nextName
                line2 = ""
                line3 = ""
                val nextDue = formatDueDate(localized, state.nextDueAt)
                    ?.let { localized.getString(R.string.widget_next_due, it) }
                val special = if (state.specialCareDue > 0) {
                    localized.getString(
                        R.string.widget_special_care_due, state.specialCareDue
                    )
                } else {
                    null
                }
                subtitle = listOfNotNull(nextDue, special).joinToString(" · ")
                more = ""
            } else {
                title = localized.getString(R.string.widget_title_empty)
                line1 = ""
                line2 = ""
                line3 = ""
                subtitle = if (state.specialCareDue > 0) {
                    localized.getString(
                        R.string.widget_special_care_due, state.specialCareDue
                    )
                } else {
                    ""
                }
                more = localized.getString(R.string.widget_empty_hint)
            }

            views.setTextViewText(R.id.widget_title, title)
            views.setTextViewText(R.id.widget_line1, line1)
            views.setTextViewText(R.id.widget_line2, line2)
            views.setTextViewText(R.id.widget_line3, line3)
            views.setTextViewText(R.id.widget_subtitle, subtitle)
            views.setTextViewText(R.id.widget_more, more)
            views.setViewVisibility(
                R.id.widget_line1, if (line1.isBlank()) View.GONE else View.VISIBLE
            )
            views.setViewVisibility(
                R.id.widget_line2, if (line2.isBlank()) View.GONE else View.VISIBLE
            )
            views.setViewVisibility(
                R.id.widget_line3, if (line3.isBlank()) View.GONE else View.VISIBLE
            )
            views.setViewVisibility(
                R.id.widget_subtitle, if (subtitle.isBlank()) View.GONE else View.VISIBLE
            )
            views.setViewVisibility(
                R.id.widget_more, if (more.isBlank()) View.GONE else View.VISIBLE
            )

            val openApp = PendingIntent.getActivity(
                context,
                0,
                Intent(context, MainActivity::class.java).apply {
                    flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
                },
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            views.setOnClickPendingIntent(R.id.widget_root, openApp)
            return views
        }

        /** Widget strings follow the in-app language, not just the device. */
        private fun localizedContext(context: Context): Context {
            val prefs = context.getSharedPreferences(MainActivity.PREFS, Context.MODE_PRIVATE)
            val tag = prefs.getString(MainActivity.KEY_LANGUAGE, null)
                ?.takeIf { it.isNotBlank() }
                ?: return context
            val locale = Locale.forLanguageTag(tag)
            val config = Configuration(context.resources.configuration)
            config.setLocale(locale)
            return context.createConfigurationContext(config)
        }

        private fun parseInstant(value: String?): Instant? {
            if (value.isNullOrBlank()) return null
            return runCatching { OffsetDateTime.parse(value).toInstant() }
                .recoverCatching { Instant.parse(value) }
                .getOrNull()
        }

        private fun formatDueDate(context: Context, value: String?): String? {
            val instant = parseInstant(value) ?: return null
            val locale = context.resources.configuration.locales[0]
            return DateFormat.getDateInstance(DateFormat.MEDIUM, locale)
                .format(Date.from(instant))
        }
    }
}
