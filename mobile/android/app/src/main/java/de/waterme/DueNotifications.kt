package de.waterme

import android.Manifest
import android.app.Notification
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import org.json.JSONObject

/**
 * Builds the daily due-plant notifications, one per due plant with quick
 * actions ("Gegossen" / "Später gießen"). All notification IDs posted by this
 * object are remembered in SharedPreferences so they can be replaced by the next
 * reminder ([post]) or removed once the plant was cared for ([update]).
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

    /** App, receiver and sync worker may update at the same time. */
    private val mutex = Mutex()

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

    private fun storeIds(context: Context, ids: Collection<Int>) {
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
     * The daily reminder: replace whatever is visible by one notification per
     * plant that needs care now. Only [DailyReminder] calls this, so nothing
     * new appears outside the chosen time. Returns the number of plants.
     */
    suspend fun post(context: Context, repo: WaterMeRepository): Int = mutex.withLock {
        cancelAll(context)
        if (!hasPermission(context)) return@withLock 0
        val items = dueItems(context, repo)
        if (items.isEmpty()) return@withLock 0
        val manager = NotificationManagerCompat.from(context)
        items.forEach { manager.notify(it.id, plantNotification(context, it)) }
        manager.notify(SUMMARY_ID, summaryNotification(context, items.size))
        storeIds(context, items.map { it.id } + SUMMARY_ID)
        items.size
    }

    /**
     * Bring the visible reminders in line with the current data after care in
     * the app, a quick action or a sync. Notifications of plants that are done
     * disappear; new ones are never added and nothing makes a sound.
     */
    suspend fun update(context: Context, repo: WaterMeRepository): Unit = mutex.withLock {
        val stored = storedIds(context).toSet()
        if (stored.isEmpty()) return@withLock
        val manager = NotificationManagerCompat.from(context)
        // Read the data first: if that fails, the reminders stay as they are.
        val due = dueItems(context, repo)
        val active = manager.activeNotifications.associateBy { it.id }
        val kept = ReminderPlan.stillVisible(stored.intersect(active.keys), due)
        val keptIds = kept.map { it.id }.toSet()

        (stored - keptIds - SUMMARY_ID).forEach { manager.cancel(it) }
        if (kept.isEmpty() || !hasPermission(context)) {
            manager.cancel(SUMMARY_ID)
            storeIds(context, emptyList())
            return@withLock
        }
        val postedAt = active.values.firstOrNull { it.id in stored }?.notification?.`when`
        for (item in kept) {
            val shownText = active[item.id]?.notification?.extras
                ?.getCharSequence(NotificationCompat.EXTRA_TEXT)?.toString()
            if (shownText == item.text) continue
            manager.notify(item.id, plantNotification(context, item, silentSince = postedAt))
        }
        val summary = active[SUMMARY_ID]
        if (summary != null) {
            manager.notify(
                SUMMARY_ID,
                summaryNotification(context, kept.size, silentSince = summary.notification.`when`),
            )
        }
        storeIds(context, keptIds + SUMMARY_ID)
    }

    /** True while at least one plant reminder is still on screen. */
    fun anyVisible(context: Context): Boolean {
        val plants = storedIds(context).toSet() - SUMMARY_ID
        if (plants.isEmpty()) return false
        return NotificationManagerCompat.from(context).activeNotifications.any { it.id in plants }
    }

    /**
     * Everything that needs care now. Due care tasks are part of the plant's
     * watering notification; plants with only a care task get their own one
     * without the watering action, so Special Care is never silent.
     */
    private suspend fun dueItems(
        context: Context,
        repo: WaterMeRepository,
    ): List<ReminderPlan.Item> {
        val appName = context.getString(R.string.app_name)
        val due = repo.due()
        val care = repo.specialCareDue()
        val tasksByPlant = LinkedHashMap<String, MutableList<JSONObject>>()
        for (i in 0 until care.length()) {
            val task = care.optJSONObject(i) ?: continue
            val plantId = task.optString("plant_id")
            if (plantId.isBlank() || task.optString("name").isBlank()) continue
            tasksByPlant.getOrPut(plantId) { ArrayList() }.add(task)
        }
        fun careText(plantId: String): String? = tasksByPlant[plantId]?.let { tasks ->
            context.getString(
                R.string.notification_special_care,
                tasks.map { it.optString("name") }.distinct().joinToString(", "),
            )
        }

        val items = ArrayList<ReminderPlan.Item>()
        for (i in 0 until due.length()) {
            val entry = due.optJSONObject(i) ?: continue
            val plant = entry.optJSONObject("plant") ?: continue
            val plantId = plant.optString("id").takeIf { it.isNotBlank() } ?: continue
            val dueDate = formatDateValue(context, entry.optString("due_at"))
            val parts = listOfNotNull(
                plant.optString("room").trim().takeIf { it.isNotEmpty() },
                careText(plantId),
                dueDate?.takeIf { it.isNotBlank() }
                    ?.let { context.getString(R.string.widget_next_due, it) },
            )
            items.add(
                ReminderPlan.Item(
                    plantId = plantId,
                    watering = true,
                    title = plant.optString("name").ifBlank { appName },
                    text = parts.joinToString(" · ")
                        .ifBlank { context.getString(R.string.action_water) },
                )
            )
        }
        val wateringIds = items.map { it.plantId }.toSet()
        for ((plantId, tasks) in tasksByPlant) {
            if (plantId in wateringIds) continue
            val parts = listOfNotNull(
                tasks.first().optString("room").trim().takeIf { it.isNotEmpty() },
                careText(plantId),
            )
            items.add(
                ReminderPlan.Item(
                    plantId = plantId,
                    watering = false,
                    title = tasks.first().optString("plant_name").ifBlank { appName },
                    text = parts.joinToString(" · "),
                )
            )
        }
        return items
    }

    /** [silentSince]: keep the original time and make no sound (updates only). */
    private fun baseNotification(
        context: Context,
        silentSince: Long?,
    ): NotificationCompat.Builder {
        val openApp = PendingIntent.getActivity(
            context,
            0,
            Intent(context, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        return NotificationCompat.Builder(context, WaterMeApplication.CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_launcher_monochrome)
            .setPriority(NotificationCompat.PRIORITY_DEFAULT)
            .setAutoCancel(true)
            .setOnlyAlertOnce(true)
            .setGroup(GROUP_KEY)
            .setGroupAlertBehavior(NotificationCompat.GROUP_ALERT_SUMMARY)
            .setContentIntent(openApp)
            .apply {
                if (silentSince != null) {
                    setSilent(true)
                    setWhen(silentSince)
                }
            }
    }

    private fun plantNotification(
        context: Context,
        item: ReminderPlan.Item,
        silentSince: Long? = null,
    ): Notification {
        val builder = baseNotification(context, silentSince)
            .setContentTitle(item.title)
            .setContentText(item.text)
            .setStyle(NotificationCompat.BigTextStyle().bigText(item.text))
        if (item.watering) {
            val hash = ReminderPlan.plantHash(item.plantId)
            builder.addAction(
                0,
                context.getString(R.string.notification_action_watered),
                actionPendingIntent(context, ACTION_WATER, item.plantId, hash * 2 + 1),
            ).addAction(
                0,
                context.getString(R.string.action_snooze),
                actionPendingIntent(context, ACTION_SNOOZE, item.plantId, hash * 2 + 2),
            )
        }
        return builder.build()
    }

    private fun summaryNotification(
        context: Context,
        count: Int,
        silentSince: Long? = null,
    ): Notification {
        val text = if (count == 1) {
            context.getString(R.string.notification_due_one)
        } else {
            context.getString(R.string.notification_due, count)
        }
        return baseNotification(context, silentSince)
            .setContentTitle(context.getString(R.string.notification_title))
            .setContentText(text)
            .setStyle(NotificationCompat.InboxStyle().setSummaryText(text))
            .setGroupSummary(true)
            .build()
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
