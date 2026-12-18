package de.waterme

import android.Manifest
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat

/**
 * Builds the daily due-plant notifications, one per due plant with quick
 * actions ("Gegossen" / "Später gießen"). All notification IDs posted by this
 * object are remembered in SharedPreferences so a refresh can cancel the
 * previous set before posting the current one (e.g. after an action from the
 * notification or after a pause).
 */
object DueNotifications {
    const val ACTION_WATER = "de.waterme.action.NOTIFICATION_WATER"
    const val ACTION_SNOOZE = "de.waterme.action.NOTIFICATION_SNOOZE"
    const val EXTRA_PLANT_ID = "plant_id"
    const val SNOOZE_DAYS = 3

    private const val GROUP_KEY = "de.waterme.due"
    private const val SUMMARY_ID = 1001
    private const val PREFS_KEY = "active_notification_ids"

    private fun hasPermission(context: Context): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
            ContextCompat.checkSelfPermission(
                context,
                Manifest.permission.POST_NOTIFICATIONS,
            ) == PackageManager.PERMISSION_GRANTED

    private fun storedIds(context: Context): List<Int> {
        val prefs = context.getSharedPreferences(MainActivity.PREFS, Context.MODE_PRIVATE)
        val raw = prefs.getString(PREFS_KEY, null) ?: return emptyList()
        if (raw.isBlank()) return emptyList()
        return raw.split(',').mapNotNull { it.trim().toIntOrNull() }
    }

    private fun storeIds(context: Context, ids: List<Int>) {
        context.getSharedPreferences(MainActivity.PREFS, Context.MODE_PRIVATE)
            .edit()
            .putString(PREFS_KEY, ids.joinToString(","))
            .apply()
    }

    /** Remove every reminder notification posted by this app. */
    fun cancelAll(context: Context) {
        val manager = NotificationManagerCompat.from(context)
        storedIds(context).forEach { id ->
            runCatching { manager.cancel(id) }
        }
        storeIds(context, emptyList())
    }

    /**
     * Rebuild the reminder notifications from the current due list. Stale
     * notifications are always cancelled first, even when the pause is active
     * or the permission was revoked.
     */
    suspend fun refresh(context: Context, repo: WaterMeRepository) {
        val manager = NotificationManagerCompat.from(context)
        storedIds(context).forEach { id ->
            runCatching { manager.cancel(id) }
        }
        storeIds(context, emptyList())
        if (!hasPermission(context)) return

        val due = repo.due()
        if (due.length() == 0) return

        val openApp = PendingIntent.getActivity(
            context,
            0,
            Intent(context, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val postedIds = ArrayList<Int>()
        for (index in 0 until due.length()) {
            val item = due.optJSONObject(index) ?: continue
            val plant = item.optJSONObject("plant") ?: continue
            val plantId = plant.optString("id").takeIf { it.isNotBlank() } ?: continue
            val name = plant.optString("name").ifBlank { context.getString(R.string.app_name) }
            val room = plant.optString("room").trim()
            val dueDate = formatDateValue(context, item.optString("due_at"))
            val parts = ArrayList<String>(2)
            if (room.isNotEmpty()) parts.add(room)
            if (!dueDate.isNullOrBlank()) {
                parts.add(context.getString(R.string.widget_next_due, dueDate))
            }
            val text = parts.joinToString(" · ").ifBlank { context.getString(R.string.action_water) }

            val hash = plantId.hashCode() and 0x0FFFFFFF
            val notificationId = 2000 + (hash % 100_000_000)
            val waterIntent = actionPendingIntent(
                context, ACTION_WATER, plantId, hash * 2 + 1
            )
            val snoozeIntent = actionPendingIntent(
                context, ACTION_SNOOZE, plantId, hash * 2 + 2
            )

            val notification = NotificationCompat.Builder(
                context,
                WaterMeApplication.CHANNEL_ID,
            )
                .setSmallIcon(R.drawable.ic_launcher_monochrome)
                .setContentTitle(name)
                .setContentText(text)
                .setStyle(NotificationCompat.BigTextStyle().bigText(text))
                .setPriority(NotificationCompat.PRIORITY_DEFAULT)
                .setAutoCancel(true)
                .setOnlyAlertOnce(true)
                .setGroup(GROUP_KEY)
                .setGroupAlertBehavior(NotificationCompat.GROUP_ALERT_SUMMARY)
                .setContentIntent(openApp)
                .addAction(
                    0,
                    context.getString(R.string.notification_action_watered),
                    waterIntent,
                )
                .addAction(
                    0,
                    context.getString(R.string.action_snooze),
                    snoozeIntent,
                )
                .build()
            manager.notify(notificationId, notification)
            postedIds.add(notificationId)
        }

        if (postedIds.isNotEmpty()) {
            val count = postedIds.size
            val summaryText = if (count == 1) {
                context.getString(R.string.notification_due_one)
            } else {
                context.getString(R.string.notification_due, count)
            }
            val summary = NotificationCompat.Builder(
                context,
                WaterMeApplication.CHANNEL_ID,
            )
                .setSmallIcon(R.drawable.ic_launcher_monochrome)
                .setContentTitle(context.getString(R.string.notification_title))
                .setContentText(summaryText)
                .setStyle(NotificationCompat.InboxStyle().setSummaryText(summaryText))
                .setPriority(NotificationCompat.PRIORITY_DEFAULT)
                .setAutoCancel(true)
                .setOnlyAlertOnce(true)
                .setGroup(GROUP_KEY)
                .setGroupSummary(true)
                .setGroupAlertBehavior(NotificationCompat.GROUP_ALERT_SUMMARY)
                .setContentIntent(openApp)
                .build()
            manager.notify(SUMMARY_ID, summary)
            postedIds.add(SUMMARY_ID)
        }
        storeIds(context, postedIds)
    }

    private fun actionPendingIntent(
        context: Context,
        action: String,
        plantId: String,
        requestCode: Int,
    ): PendingIntent {
        val intent = Intent(context, NotificationActionReceiver::class.java).apply {
            this.action = action
            putExtra(EXTRA_PLANT_ID, plantId)
        }
        return PendingIntent.getBroadcast(
            context,
            requestCode,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }
}
