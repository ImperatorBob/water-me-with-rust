package de.waterme

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import androidx.work.CoroutineWorker
import androidx.work.WorkerParameters

/** Periodic background sync (WorkManager) + reminder notifications. */
class SyncWorker(context: Context, params: WorkerParameters) : CoroutineWorker(context, params) {

    override suspend fun doWork(): Result {
        return try {
            val tokenStore = TokenStore(applicationContext)
            val repo = WaterMeRepository(
                applicationContext.filesDir.resolve("water-me.db").absolutePath
            )
            try {
                val storedToken = tokenStore.accessToken("google-drive")
                val provider = if (storedToken != null) "google-drive" else "local"
                val token = if (provider == "google-drive") {
                    val refresh = tokenStore.refreshToken("google-drive")
                    if (refresh != null) {
                        val flow = OAuthFlow(
                            applicationContext,
                            mapOf(
                                "google-drive" to applicationContext.getString(
                                    R.string.oauth_client_id_google
                                )
                            ),
                            MainActivity.REDIRECT_URI,
                        )
                        val renewed = flow.refresh("google-drive", refresh)
                        tokenStore.save("google-drive", renewed, refresh)
                        renewed
                    } else {
                        storedToken
                    }
                } else {
                    null
                }

                repo.sync(provider, token)
                val due = repo.due().length()
                if (due > 0) notifyDue(due)
                Result.success()
            } finally {
                repo.close()
            }
        } catch (e: Exception) {
            Result.retry()
        }
    }

    private fun notifyDue(count: Int) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ContextCompat.checkSelfPermission(
                applicationContext,
                Manifest.permission.POST_NOTIFICATIONS,
            ) != PackageManager.PERMISSION_GRANTED
        ) {
            return
        }

        val notification = NotificationCompat.Builder(
            applicationContext,
            WaterMeApplication.CHANNEL_ID,
        )
            .setSmallIcon(android.R.drawable.ic_dialog_info)
            .setContentTitle("Water Me")
            .setContentText("$count Pflanzen müssen gegossen werden")
            .setPriority(NotificationCompat.PRIORITY_DEFAULT)
            .setAutoCancel(true)
            .build()
        NotificationManagerCompat.from(applicationContext).notify(NOTIFICATION_ID, notification)
    }

    companion object {
        private const val NOTIFICATION_ID = 1001
    }
}
