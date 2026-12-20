package de.waterme

import android.app.AlarmManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import java.util.Calendar

/**
 * Daily reminder scheduling.
 *
 * WorkManager alone is not reliable for a time-of-day reminder: Android
 * defers periodic work in Doze mode and in the "restricted" app standby
 * bucket, sometimes for hours or until the app is opened again. The alarm
 * below uses [AlarmManager.setAndAllowWhileIdle], which is delivered even
 * while the device is idle (inexact, but no `SCHEDULE_EXACT_ALARM`
 * permission needed). The WorkManager worker stays in place as a second
 * safety net and re-arms the alarm whenever it runs.
 */
object ReminderAlarm {
    const val ACTION_REMIND = "de.waterme.action.REMIND"

    private const val REQUEST_CODE = 4711
    private const val PREFS_KEY_NEXT_AT = "reminder_next_at"

    /** Next local occurrence of hour:minute, strictly in the future. */
    fun nextTriggerAt(hour: Int, minute: Int, now: Long = System.currentTimeMillis()): Long {
        val calendar = Calendar.getInstance().apply {
            timeInMillis = now
            set(Calendar.HOUR_OF_DAY, hour)
            set(Calendar.MINUTE, minute)
            set(Calendar.SECOND, 0)
            set(Calendar.MILLISECOND, 0)
            if (timeInMillis <= now) add(Calendar.DAY_OF_YEAR, 1)
        }
        return calendar.timeInMillis
    }

    /** Next occurrence after a fired alarm: always tomorrow at hour:minute. */
    fun tomorrowAt(hour: Int, minute: Int, now: Long = System.currentTimeMillis()): Long {
        val calendar = Calendar.getInstance().apply {
            timeInMillis = now
            set(Calendar.HOUR_OF_DAY, hour)
            set(Calendar.MINUTE, minute)
            set(Calendar.SECOND, 0)
            set(Calendar.MILLISECOND, 0)
            add(Calendar.DAY_OF_YEAR, 1)
        }
        return calendar.timeInMillis
    }

    fun nextAt(context: Context): Long? {
        val value = prefs(context).getLong(PREFS_KEY_NEXT_AT, 0L)
        return value.takeIf { it > 0L }
    }

    fun schedule(context: Context, hour: Int, minute: Int) {
        arm(context, nextTriggerAt(hour, minute))
    }

    fun scheduleTomorrow(context: Context, hour: Int, minute: Int) {
        arm(context, tomorrowAt(hour, minute))
    }

    fun cancel(context: Context) {
        val manager = context.getSystemService(AlarmManager::class.java) ?: return
        runCatching { manager.cancel(pendingIntent(context)) }
        prefs(context).edit().remove(PREFS_KEY_NEXT_AT).apply()
    }

    private fun arm(context: Context, triggerAt: Long) {
        val manager = context.getSystemService(AlarmManager::class.java) ?: return
        val pending = pendingIntent(context)
        val result = runCatching {
            manager.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAt, pending)
        }
        if (result.isFailure) {
            // Some OEM builds refuse wake-up alarms for background-restricted
            // apps; log it so bug reports can show why reminders stay silent.
            EventLog.append(
                context,
                "reminder",
                "alarm rejected: ${result.exceptionOrNull()?.message ?: "unknown"}",
            )
            return
        }
        prefs(context).edit().putLong(PREFS_KEY_NEXT_AT, triggerAt).apply()
        val formatted = java.text.DateFormat.getDateTimeInstance(
            java.text.DateFormat.MEDIUM,
            java.text.DateFormat.SHORT,
            java.util.Locale.getDefault(),
        ).format(java.util.Date(triggerAt))
        EventLog.append(context, "reminder", "alarm scheduled for $formatted")
    }

    private fun pendingIntent(context: Context): PendingIntent {
        val intent = Intent(context, ReminderAlarmReceiver::class.java).apply {
            action = ACTION_REMIND
        }
        return PendingIntent.getBroadcast(
            context,
            REQUEST_CODE,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    private fun prefs(context: Context) =
        context.getSharedPreferences(MainActivity.PREFS, Context.MODE_PRIVATE)
}
