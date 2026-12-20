package de.waterme

import android.content.Context
import androidx.work.CoroutineWorker
import androidx.work.WorkerParameters

/** Daily reminder at the user-configured notification time (local DB only). */
class ReminderWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {

    override suspend fun doWork(): Result {
        return try {
            val repo = WaterMeRepository(
                applicationContext.filesDir.resolve("water-me.db").absolutePath
            )
            try {
                DueNotifications.refresh(applicationContext, repo)
                WaterMeWidget.requestUpdate(applicationContext)
                // Heal the Doze-safe alarm if it was lost (reboot, force
                // stop, OEM alarm cleanup). Does not change the user's time.
                val prefs = applicationContext.getSharedPreferences(
                    MainActivity.PREFS, Context.MODE_PRIVATE
                )
                ReminderAlarm.schedule(
                    applicationContext,
                    prefs.getInt(MainActivity.KEY_NOTIFY_HOUR, MainActivity.DEFAULT_NOTIFY_HOUR),
                    prefs.getInt(MainActivity.KEY_NOTIFY_MINUTE, MainActivity.DEFAULT_NOTIFY_MINUTE),
                )
                Result.success()
            } finally {
                repo.close()
            }
        } catch (e: Exception) {
            EventLog.append(
                applicationContext,
                "reminder",
                "worker failed: ${e.message ?: e.javaClass.simpleName}",
            )
            Result.retry()
        }
    }
}
