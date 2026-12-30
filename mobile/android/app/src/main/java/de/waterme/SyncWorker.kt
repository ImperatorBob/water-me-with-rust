package de.waterme

import android.content.Context
import androidx.work.CoroutineWorker
import androidx.work.WorkerParameters

/** Periodic background sync (WorkManager). Reminders live in ReminderWorker. */
class SyncWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {

    override suspend fun doWork(): Result {
        return try {
            val folderSync = FolderSync(applicationContext)
            if (!folderSync.isConfigured()) {
                // Nothing connected yet: stay idle instead of retrying forever,
                // but still refresh the home-screen widget.
                WaterMeWidget.requestUpdate(applicationContext)
                return Result.success()
            }
            val repo = WaterMeRepository(
                applicationContext.filesDir.resolve("water-me.db").absolutePath
            )
            try {
                folderSync.sync(repo)
                WaterMeWidget.requestUpdate(applicationContext)
                Result.success()
            } finally {
                repo.close()
            }
        } catch (e: Exception) {
            EventLog.append(
                applicationContext,
                "sync",
                "worker failed: ${e.message ?: e.javaClass.simpleName}",
            )
            Result.retry()
        }
    }
}
