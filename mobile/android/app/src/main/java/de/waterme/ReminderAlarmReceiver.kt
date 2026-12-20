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
 * Fires the daily reminder alarm and re-arms it for the next day. Also
 * restores the alarm after a reboot, an app update or a manual clock/time
 * zone change, because AlarmManager forgets pending alarms in those cases.
 */
class ReminderAlarmReceiver : BroadcastReceiver() {

    override fun onReceive(context: Context, intent: Intent) {
        val action = intent.action ?: return
        val prefs = context.getSharedPreferences(MainActivity.PREFS, Context.MODE_PRIVATE)
        val hour = prefs.getInt(MainActivity.KEY_NOTIFY_HOUR, MainActivity.DEFAULT_NOTIFY_HOUR)
        val minute = prefs.getInt(MainActivity.KEY_NOTIFY_MINUTE, MainActivity.DEFAULT_NOTIFY_MINUTE)

        when (action) {
            ReminderAlarm.ACTION_REMIND -> {
                // Always re-arm for tomorrow first: a missed re-arm would
                // silence the reminder permanently.
                ReminderAlarm.scheduleTomorrow(context, hour, minute)
                val pending = goAsync()
                val appContext = context.applicationContext
                CoroutineScope(SupervisorJob() + Dispatchers.IO).launch {
                    try {
                        val repo = WaterMeRepository(
                            appContext.filesDir.resolve("water-me.db").absolutePath
                        )
                        try {
                            DueNotifications.refresh(appContext, repo)
                            WaterMeWidget.requestUpdate(appContext)
                        } finally {
                            repo.close()
                        }
                    } catch (e: Exception) {
                        Log.w(TAG, "reminder alarm failed: ${e.message}")
                        EventLog.append(
                            appContext,
                            "reminder",
                            "alarm failed: ${e.message ?: e.javaClass.simpleName}",
                        )
                    } finally {
                        pending.finish()
                    }
                }
            }

            Intent.ACTION_BOOT_COMPLETED,
            Intent.ACTION_MY_PACKAGE_REPLACED,
            Intent.ACTION_TIME_CHANGED,
            Intent.ACTION_TIMEZONE_CHANGED,
            -> ReminderAlarm.schedule(context, hour, minute)
        }
    }

    private companion object {
        const val TAG = "WaterMe"
    }
}
