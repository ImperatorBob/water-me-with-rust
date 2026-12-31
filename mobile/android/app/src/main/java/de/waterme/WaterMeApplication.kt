package de.waterme

import android.app.Application
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.os.Build
import androidx.work.Constraints
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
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

        ensureReminderScheduled(this)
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

        /**
         * Plan alarm and worker for the chosen time. Called on app start and
         * after every reminder: a periodic worker otherwise counts 24 hours
         * from its last run, so one late run would shift it for good.
         */
        fun ensureReminderScheduled(context: Context, timeChanged: Boolean = false) {
            val prefs = context.getSharedPreferences(MainActivity.PREFS, Context.MODE_PRIVATE)
            val at = ReminderAlarm.schedule(
                context,
                prefs.getInt(MainActivity.KEY_NOTIFY_HOUR, MainActivity.DEFAULT_NOTIFY_HOUR),
                prefs.getInt(MainActivity.KEY_NOTIFY_MINUTE, MainActivity.DEFAULT_NOTIFY_MINUTE),
                timeChanged,
            )
            WorkManager.getInstance(context).enqueueUniquePeriodicWork(
                REMINDER_WORK_NAME,
                ExistingPeriodicWorkPolicy.UPDATE,
                PeriodicWorkRequestBuilder<ReminderWorker>(1, TimeUnit.DAYS)
                    .setNextScheduleTimeOverride(at)
                    .build(),
            )
        }
    }
}
