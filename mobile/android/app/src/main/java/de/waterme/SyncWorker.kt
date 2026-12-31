package de.waterme

import android.content.Context
import androidx.work.Constraints
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import java.util.concurrent.TimeUnit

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
                // Plants watered on another device no longer need a reminder.
                DueNotifications.update(applicationContext, repo)
                WaterMeWidget.requestUpdate(applicationContext)
                if (WATCH_NAME in tags && !DueNotifications.anyVisible(applicationContext)) {
                    WorkManager.getInstance(applicationContext).cancelUniqueWork(WATCH_NAME)
                }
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

    companion object {
        private const val WATCH_NAME = "water-me-reminder-sync"

        private val online = Constraints.Builder()
            .setRequiredNetworkType(NetworkType.CONNECTED)
            .build()

        /** One background sync as soon as there is a network. */
        fun enqueueNow(context: Context) {
            if (!FolderSync(context).isConfigured()) return
            WorkManager.getInstance(context).enqueue(
                OneTimeWorkRequestBuilder<SyncWorker>().setConstraints(online).build()
            )
        }

        /**
         * Sync now and then every 15 minutes (the shortest interval Android
         * allows) until no reminder is visible any more, so a plant watered on
         * another device does not stay in the notifications for hours.
         */
        fun watchWhileRemindersVisible(context: Context) {
            if (!FolderSync(context).isConfigured()) return
            enqueueNow(context)
            WorkManager.getInstance(context).enqueueUniquePeriodicWork(
                WATCH_NAME,
                ExistingPeriodicWorkPolicy.KEEP,
                PeriodicWorkRequestBuilder<SyncWorker>(15, TimeUnit.MINUTES)
                    .setInitialDelay(15, TimeUnit.MINUTES)
                    .setConstraints(online)
                    .addTag(WATCH_NAME)
                    .build(),
            )
        }
    }
}
