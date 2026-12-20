package de.waterme

import android.Manifest
import android.app.NotificationManager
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

    private const val TEST_ID = 9001

    private fun hasPermission(context: Context): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
            ContextCompat.checkSelfPermission(
                context,
                Manifest.permission.POST_NOTIFICATIONS,
            ) == PackageManager.PERMISSION_GRANTED

    /**
     * True when the system will suppress our notifications: either the
     * Android 13+ runtime permission was denied, all app notifications were
     * turned off, or the reminder channel itself was disabled by the user.
     */
    fun isBlocked(context: Context): Boolean {
        if (!hasPermission(context)) return true
        val manager = NotificationManagerCompat.from(context)
        if (!manager.areNotificationsEnabled()) return true
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val channel = manager.getNotificationChannel(WaterMeApplication.CHANNEL_ID)
            if (channel != null && channel.importance == NotificationManager.IMPORTANCE_NONE) {
                return true
            }
        }
        return false
    }

    /** Post a test reminder so the user can verify notifications on this device. */
    fun postTest(context: Context): Boolean {
        if (isBlocked(context)) return false
        val notification = NotificationCompat.Builder(context, WaterMeApplication.CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_launcher_monochrome)
            .setContentTitle(context.getString(R.string.notification_title))
            .setContentText(context.getString(R.string.settings_notification_test_sent))
            .setPriority(NotificationCompat.PRIORITY_DEFAULT)
            .setAutoCancel(true)
            .build()
        return runCatching {
            NotificationManagerCompat.from(context).notify(TEST_ID, notification)
        }.isSuccess
    }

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
        // Extra care tasks are shown in the plant's notification while the
        // watering reminder stays the primary notification (one per due plant).
        // Plants with only a due special-care task still get a reminder (no
        // watering quick action), so Special Care is never silent.
        val duePlantIds = HashSet<String>()
        for (i in 0 until due.length()) {
            val plant = due.optJSONObject(i)?.optJSONObject("plant") ?: continue
            val plantId = plant.optString("id")
            if (plantId.isNotBlank()) duePlantIds.add(plantId)
        }
        data class SpecialCarePlant(
            val name: String,
            val room: String,
            val tasks: MutableList<String> = ArrayList(),
        )
        val specialByPlant = LinkedHashMap<String, SpecialCarePlant>()
        runCatching {
            val care = repo.specialCareDue()
            for (i in 0 until care.length()) {
                val task = care.optJSONObject(i) ?: continue
                val plantId = task.optString("plant_id")
                val taskName = task.optString("name")
                if (plantId.isBlank() || taskName.isBlank()) continue
                val entry = specialByPlant.getOrPut(plantId) {
                    SpecialCarePlant(
                        name = task.optString("plant_name")
                            .ifBlank { context.getString(R.string.app_name) },
                        room = task.optString("room").trim(),
                    )
                }
                if (entry.tasks.none { it == taskName }) entry.tasks.add(taskName)
            }
        }
        if (due.length() == 0 && specialByPlant.isEmpty()) return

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
            specialByPlant[plantId]?.tasks?.takeIf { it.isNotEmpty() }?.let { names ->
                parts.add(
                    context.getString(
                        R.string.notification_special_care,
                        names.joinToString(", "),
                    )
                )
            }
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

        // Reminders for plants that only have a due special-care task.
        for ((plantId, info) in specialByPlant) {
            if (plantId in duePlantIds) continue
            val parts = ArrayList<String>(2)
            if (info.room.isNotEmpty()) parts.add(info.room)
            parts.add(
                context.getString(
                    R.string.notification_special_care,
                    info.tasks.joinToString(", "),
                )
            )
            val text = parts.joinToString(" · ")
            val hash = plantId.hashCode() and 0x0FFFFFFF
            val notificationId = 100_000_000 + (hash % 100_000_000)
            val notification = NotificationCompat.Builder(
                context,
                WaterMeApplication.CHANNEL_ID,
            )
                .setSmallIcon(R.drawable.ic_launcher_monochrome)
                .setContentTitle(info.name)
                .setContentText(text)
                .setStyle(NotificationCompat.BigTextStyle().bigText(text))
                .setPriority(NotificationCompat.PRIORITY_DEFAULT)
                .setAutoCancel(true)
                .setOnlyAlertOnce(true)
                .setGroup(GROUP_KEY)
                .setGroupAlertBehavior(NotificationCompat.GROUP_ALERT_SUMMARY)
                .setContentIntent(openApp)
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
