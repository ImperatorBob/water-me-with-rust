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
                Result.success()
            } finally {
                repo.close()
            }
        } catch (e: Exception) {
            Result.retry()
        }
    }
}
