package de.waterme

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log
import androidx.work.Constraints
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.WorkManager
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch

/**
 * Handles the quick actions on the due-plant notification: "Gegossen" records
 * a watering event, "Später gießen" snoozes the plant by
 * [DueNotifications.SNOOZE_DAYS] days (no watering event). Both are
 * append-only Rust operations; afterwards the remaining notifications and the
 * widget are refreshed and a one-shot background sync is queued when a sync
 * folder is connected.
 */
class NotificationActionReceiver : BroadcastReceiver() {

    override fun onReceive(context: Context, intent: Intent) {
        val action = intent.action ?: return
        val plantId = intent.getStringExtra(DueNotifications.EXTRA_PLANT_ID) ?: return
        if (action != DueNotifications.ACTION_WATER &&
            action != DueNotifications.ACTION_SNOOZE
        ) {
            return
        }

        val pendingResult = goAsync()
        val appContext = context.applicationContext
        CoroutineScope(SupervisorJob() + Dispatchers.IO).launch {
            try {
                val repo = WaterMeRepository(
                    appContext.filesDir.resolve("water-me.db").absolutePath
                )
                try {
                    when (action) {
                        DueNotifications.ACTION_WATER -> repo.water(plantId)
                        DueNotifications.ACTION_SNOOZE ->
                            repo.snooze(plantId, DueNotifications.SNOOZE_DAYS)
                    }
                    repo.refreshSchedules()
                    DueNotifications.refresh(appContext, repo)
                    WaterMeWidget.requestUpdate(appContext)
                } finally {
                    repo.close()
                }
                if (FolderSync(appContext).isConfigured()) {
                    val constraints = Constraints.Builder()
                        .setRequiredNetworkType(NetworkType.CONNECTED)
                        .build()
                    WorkManager.getInstance(appContext).enqueue(
                        OneTimeWorkRequestBuilder<SyncWorker>()
                            .setConstraints(constraints)
                            .build()
                    )
                }
            } catch (e: Exception) {
                Log.w(TAG, "notification action failed: ${e.message}")
            } finally {
                pendingResult.finish()
            }
        }
    }

    companion object {
        private const val TAG = "WaterMe"
    }
}
