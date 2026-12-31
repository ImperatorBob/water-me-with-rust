package de.waterme

import android.content.Context
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

/**
 * The one place that posts the daily reminder. Alarm and worker both call it
 * and share a single planned time, so the reminder appears once per day.
 */
object DailyReminder {
    private val mutex = Mutex()

    /** Post the reminder if it is due and plan the next one. */
    suspend fun run(context: Context, source: String): Unit = mutex.withLock {
        val plannedAt = ReminderAlarm.nextAt(context)
        if (!ReminderPlan.isDue(plannedAt, System.currentTimeMillis())) {
            WaterMeApplication.ensureReminderScheduled(context)
            EventLog.append(context, "reminder", "$source: not due, nothing posted")
            return@withLock
        }
        // Plan tomorrow first: a crash below must not silence the reminder.
        ReminderAlarm.markFired(context)
        WaterMeApplication.ensureReminderScheduled(context)
        try {
            val repo = WaterMeRepository(context.filesDir.resolve("water-me.db").absolutePath)
            try {
                val count = DueNotifications.post(context, repo)
                EventLog.append(context, "reminder", "$source: posted plants=$count")
                WaterMeWidget.requestUpdate(context)
                if (count > 0) SyncWorker.watchWhileRemindersVisible(context)
            } finally {
                repo.close()
            }
        } catch (e: Exception) {
            // Still open: the other trigger or the next app start retries it.
            ReminderAlarm.restorePlanned(context, plannedAt)
            throw e
        }
    }
}
