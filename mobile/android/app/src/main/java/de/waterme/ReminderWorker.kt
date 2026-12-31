package de.waterme

import android.content.Context
import androidx.work.CoroutineWorker
import androidx.work.WorkerParameters

/**
 * Safety net for [ReminderAlarm]: posts the reminder only if the alarm did not
 * already do so, and plans both for the next day at the chosen time.
 */
class ReminderWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {

    override suspend fun doWork(): Result {
        return try {
            DailyReminder.run(applicationContext, "worker")
            Result.success()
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
