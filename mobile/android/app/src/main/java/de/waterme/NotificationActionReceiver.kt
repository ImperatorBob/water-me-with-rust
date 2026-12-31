package de.waterme

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log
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
                    // The plant may have been watered in the app or on another
                    // device since the reminder; never record it twice.
                    val due = repo.due()
                    val stillDue = (0 until due.length()).any {
                        due.optJSONObject(it)?.optJSONObject("plant")
                            ?.optString("id") == plantId
                    }
                    if (!stillDue) {
                        EventLog.append(appContext, "reminder", "action ignored: already done")
                    } else if (action == DueNotifications.ACTION_WATER) {
                        repo.water(plantId)
                    } else {
                        repo.snooze(plantId, DueNotifications.SNOOZE_DAYS)
                    }
                    repo.refreshSchedules()
                    DueNotifications.update(appContext, repo)
                    WaterMeWidget.requestUpdate(appContext)
                } finally {
                    repo.close()
                }
                SyncWorker.enqueueNow(appContext)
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
