package de.waterme

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.material3.MaterialTheme
import androidx.core.content.ContextCompat
import androidx.lifecycle.lifecycleScope
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {

    private lateinit var tokenStore: TokenStore
    private lateinit var oauthFlow: OAuthFlow
    private lateinit var repo: WaterMeRepository

    private val requestNotifications =
        registerForActivityResult(ActivityResultContracts.RequestPermission()) { }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        tokenStore = TokenStore(this)
        oauthFlow = OAuthFlow(
            context = this,
            clientIds = mapOf("google-drive" to BuildConfig.OAUTH_CLIENT_ID_GOOGLE),
            redirectUri = REDIRECT_URI,
        )
        repo = WaterMeRepository(filesDir.resolve("water-me.db").absolutePath)

        // Follow the device / per-app language. Pure setter (no DB I/O), so it
        // is available before the first catalogue query from Compose.
        repo.configureLanguage(deviceLanguage(this@MainActivity))

        // Country + month recalculation on every app start. `configureClimate`
        // stores the locale country and refreshes all plant schedules at once.
        lifecycleScope.launch {
            try {
                repo.configureClimate(deviceCountry(this@MainActivity))
            } catch (e: Exception) {
                Log.w(TAG, "climate setup: ${e.message}")
            }
        }

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS)
            != PackageManager.PERMISSION_GRANTED
        ) {
            requestNotifications.launch(Manifest.permission.POST_NOTIFICATIONS)
        }

        intent?.data?.let(::handleRedirect)

        setContent {
            MaterialTheme {
                PlantListScreen(
                    repo = repo,
                    country = deviceCountry(this@MainActivity),
                    month = currentMonth(),
                    onConnect = { oauthFlow.start("google-drive") },
                )
            }
        }
    }

    override fun onResume() {
        super.onResume()
        // Month rollover while the app is running.
        lifecycleScope.launch {
            try {
                repo.refreshSchedules()
            } catch (e: Exception) {
                Log.w(TAG, "schedule refresh: ${e.message}")
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        intent.data?.let(::handleRedirect)
    }

    /** Deep link: de.waterme:/oauth2redirect?code=...&state=... */
    private fun handleRedirect(uri: Uri) {
        lifecycleScope.launch {
            try {
                val token = oauthFlow.handleRedirect(uri)
                val refresh = if (token.has("refresh_token")) {
                    token.getString("refresh_token")
                } else {
                    null
                }
                tokenStore.save("google-drive", token.getString("access_token"), refresh)
                Log.i(TAG, "OAuth token stored")
            } catch (e: Exception) {
                Log.w(TAG, "OAuth redirect failed: ${e.message}")
            }
        }
    }

    override fun onDestroy() {
        super.onDestroy()
        if (::repo.isInitialized) repo.close()
    }

    companion object {
        const val REDIRECT_URI = "de.waterme:/oauth2redirect"
        private const val TAG = "WaterMe"
    }
}
