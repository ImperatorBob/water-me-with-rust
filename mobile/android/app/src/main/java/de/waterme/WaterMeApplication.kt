package de.waterme

import android.app.Application
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.os.Build
import androidx.work.Constraints
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.PeriodicWorkRequest
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import java.util.Calendar
import java.util.concurrent.TimeUnit

class WaterMeApplication : Application() {

    override fun onCreate() {
        super.onCreate()
        CrashLog.install(this)
        createNotificationChannel()

        val constraints = Constraints.Builder()
            .setRequiredNetworkType(NetworkType.CONNECTED)
            .build()
        val syncRequest = PeriodicWorkRequestBuilder<SyncWorker>(6, TimeUnit.HOURS)
            .setConstraints(constraints)
            .build()
        WorkManager.getInstance(this).enqueueUniquePeriodicWork(
            WORK_NAME,
            ExistingPeriodicWorkPolicy.KEEP,
            syncRequest,
        )

        val prefs = getSharedPreferences(MainActivity.PREFS, Context.MODE_PRIVATE)
        val hour = prefs.getInt(MainActivity.KEY_NOTIFY_HOUR, MainActivity.DEFAULT_NOTIFY_HOUR)
        val minute = prefs.getInt(MainActivity.KEY_NOTIFY_MINUTE, MainActivity.DEFAULT_NOTIFY_MINUTE)
        ensureReminderScheduled(this, hour, minute)
    }

    private fun createNotificationChannel() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            val channel = NotificationChannel(
                CHANNEL_ID,
                getString(R.string.notification_channel_name),
                NotificationManager.IMPORTANCE_DEFAULT,
            )
            getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
        }
    }

    companion object {
        const val CHANNEL_ID = "water_me_due"
        private const val WORK_NAME = "water-me-sync"
        private const val REMINDER_WORK_NAME = "water-me-reminder"

        /** First run at the next local occurrence of hour:minute, then daily. */
        private fun reminderRequest(hour: Int, minute: Int): PeriodicWorkRequest {
            val now = Calendar.getInstance()
            val next = (now.clone() as Calendar).apply {
                set(Calendar.HOUR_OF_DAY, hour)
                set(Calendar.MINUTE, minute)
                set(Calendar.SECOND, 0)
                set(Calendar.MILLISECOND, 0)
                if (timeInMillis <= now.timeInMillis) add(Calendar.DAY_OF_YEAR, 1)
            }
            val delayMs = next.timeInMillis - now.timeInMillis
            return PeriodicWorkRequestBuilder<ReminderWorker>(1, TimeUnit.DAYS)
                .setInitialDelay(delayMs, TimeUnit.MILLISECONDS)
                .build()
        }

        /**
         * Called on app start: keep an existing daily reminder schedule and
         * arm the Doze-safe alarm. Both run the same idempotent refresh;
         * whichever fires first posts the notifications.
         */
        fun ensureReminderScheduled(context: Context, hour: Int, minute: Int) {
            WorkManager.getInstance(context).enqueueUniquePeriodicWork(
                REMINDER_WORK_NAME,
                ExistingPeriodicWorkPolicy.KEEP,
                reminderRequest(hour, minute),
            )
            ReminderAlarm.schedule(context, hour, minute)
        }

        /** Called when the user picked a new notification time. */
        fun rescheduleReminder(context: Context, hour: Int, minute: Int) {
            WorkManager.getInstance(context).enqueueUniquePeriodicWork(
                REMINDER_WORK_NAME,
                ExistingPeriodicWorkPolicy.CANCEL_AND_REENQUEUE,
                reminderRequest(hour, minute),
            )
            ReminderAlarm.schedule(context, hour, minute)
        }
    }
}
