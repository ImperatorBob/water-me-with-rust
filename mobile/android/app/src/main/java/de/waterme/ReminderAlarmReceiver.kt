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
        when (action) {
            ReminderAlarm.ACTION_REMIND -> {
                val pending = goAsync()
                val appContext = context.applicationContext
                CoroutineScope(SupervisorJob() + Dispatchers.IO).launch {
                    try {
                        DailyReminder.run(appContext, "alarm")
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
            -> WaterMeApplication.ensureReminderScheduled(context)
        }
    }

    private companion object {
        const val TAG = "WaterMe"
    }
}
