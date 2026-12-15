package de.waterme

import android.content.Context
import androidx.work.CoroutineWorker
import androidx.work.WorkerParameters

/** Periodic background sync (WorkManager). Reminders live in ReminderWorker. */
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
                                "google-drive" to BuildConfig.OAUTH_CLIENT_ID_GOOGLE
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
                Result.success()
            } finally {
                repo.close()
            }
        } catch (e: Exception) {
            Result.retry()
        }
    }
}
