package de.waterme

import android.Manifest
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.util.Log
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.core.content.ContextCompat
import androidx.lifecycle.lifecycleScope
import kotlinx.coroutines.launch
import java.util.Locale

class MainActivity : ComponentActivity() {

    private lateinit var tokenStore: TokenStore
    private lateinit var oauthFlow: OAuthFlow
    private lateinit var repo: WaterMeRepository

    private val prefs by lazy { getSharedPreferences(PREFS, Context.MODE_PRIVATE) }

    /** A placeholder client ID would always fail authorization, so guard it. */
    private val oauthConfigured: Boolean
        get() = BuildConfig.OAUTH_CLIENT_ID_GOOGLE.isNotBlank() &&
            BuildConfig.OAUTH_CLIENT_ID_GOOGLE != "REPLACE_WITH_GOOGLE_CLIENT_ID"

    private fun connectCloud() {
        if (oauthConfigured) {
            oauthFlow.start("google-drive")
        } else {
            Toast.makeText(this, getString(R.string.oauth_not_configured), Toast.LENGTH_LONG).show()
        }
    }

    private val requestNotifications =
        registerForActivityResult(ActivityResultContracts.RequestPermission()) { }

    /**
     * Applies a user-chosen app language. The device country is preserved in
     * prefs so switching language never silently changes the climate model.
     */
    override fun attachBaseContext(newBase: Context) {
        val settings = newBase.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        if (!settings.contains(KEY_DEVICE_COUNTRY)) {
            val country = newBase.resources.configuration.locales[0].country
            if (!country.isNullOrBlank()) {
                settings.edit().putString(KEY_DEVICE_COUNTRY, country).apply()
            }
        }
        val tag = settings.getString(KEY_LANGUAGE, null)
        val context = if (tag.isNullOrBlank()) {
            newBase
        } else {
            val locale = Locale.forLanguageTag(tag)
            val config = Configuration(newBase.resources.configuration)
            config.setLocale(locale)
            Locale.setDefault(locale)
            newBase.createConfigurationContext(config)
        }
        super.attachBaseContext(context)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        tokenStore = TokenStore(this)
        oauthFlow = OAuthFlow(
            context = this,
            clientIds = mapOf("google-drive" to BuildConfig.OAUTH_CLIENT_ID_GOOGLE),
            redirectUri = REDIRECT_URI,
        )
        repo = WaterMeRepository(filesDir.resolve("water-me.db").absolutePath)

        // A user-chosen language wins over the device locale; both the UI
        // (attachBaseContext) and the Rust catalogue use the same tag.
        val languageTag = prefs.getString(KEY_LANGUAGE, null) ?: deviceLanguage(this)
        repo.configureLanguage(languageTag)
        val initialCountry = effectiveCountry(this)

        // Country + month recalculation on every app start.
        lifecycleScope.launch {
            try {
                repo.configureClimate(initialCountry)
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
            var themeMode by remember { mutableStateOf(readThemeMode()) }
            var showSettings by remember { mutableStateOf(false) }
            var country by remember { mutableStateOf(initialCountry) }
            var notifyHour by remember {
                mutableStateOf(prefs.getInt(KEY_NOTIFY_HOUR, DEFAULT_NOTIFY_HOUR))
            }
            var notifyMinute by remember {
                mutableStateOf(prefs.getInt(KEY_NOTIFY_MINUTE, DEFAULT_NOTIFY_MINUTE))
            }
            // Bumped after settings changes so the list re-reads the freshly
            // recalculated intervals from the DB.
            var settingsEpoch by remember { mutableStateOf(0) }

            // Activity scope: survives the settings dialog being dismissed,
            // so an immediate close cannot cancel the A/C write.
            fun applyAirConditioning(enabled: Boolean) {
                lifecycleScope.launch {
                    try {
                        repo.configureAirConditioning(enabled)
                    } catch (e: Exception) {
                        Log.w(TAG, "air conditioning: ${e.message}")
                    }
                    settingsEpoch++
                }
            }

            WaterMeTheme(themeMode) {
                Surface(
                    modifier = Modifier.fillMaxSize(),
                    color = MaterialTheme.colorScheme.background,
                ) {
                    PlantListScreen(
                        repo = repo,
                        country = country,
                        month = currentMonth(),
                        onConnect = { connectCloud() },
                        onSettings = { showSettings = true },
                        settingsEpoch = settingsEpoch,
                    )
                }

                if (showSettings) {
                    SettingsDialog(
                        repo = repo,
                        version = repo.version(),
                        themeMode = themeMode,
                        currentLanguage = languageTag,
                        oauthConfigured = oauthConfigured,
                        onConnect = { connectCloud() },
                        onThemeModeChange = { mode ->
                            prefs.edit().putString(KEY_THEME, mode.name.lowercase()).apply()
                            themeMode = mode
                        },
                        onLanguageChange = { tag ->
                            prefs.edit().putString(KEY_LANGUAGE, tag).apply()
                            recreate()
                        },
                        onCountryChange = { code ->
                            prefs.edit().putString(KEY_COUNTRY, code).apply()
                            country = if (code.isBlank()) {
                                effectiveCountry(this@MainActivity)
                            } else {
                                code
                            }
                            settingsEpoch++
                        },
                        onAirConditioningChange = { enabled ->
                            applyAirConditioning(enabled)
                        },
                        notificationHour = notifyHour,
                        notificationMinute = notifyMinute,
                        onNotificationTimeChange = { hour, minute ->
                            prefs.edit()
                                .putInt(KEY_NOTIFY_HOUR, hour)
                                .putInt(KEY_NOTIFY_MINUTE, minute)
                                .apply()
                            notifyHour = hour
                            notifyMinute = minute
                            WaterMeApplication.rescheduleReminder(
                                applicationContext, hour, minute
                            )
                        },
                        onDataChanged = {
                            settingsEpoch++
                        },
                        onDismiss = {
                            showSettings = false
                            settingsEpoch++
                        },
                    )
                }
            }
        }
    }

    private fun readThemeMode(): ThemeMode =
        when (prefs.getString(KEY_THEME, "system")) {
            "light" -> ThemeMode.Light
            "dark" -> ThemeMode.Dark
            else -> ThemeMode.System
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
        const val PREFS = "water-me-settings"
        const val KEY_LANGUAGE = "app_language"
        const val KEY_THEME = "theme_mode"
        const val KEY_COUNTRY = "country_override"
        const val KEY_DEVICE_COUNTRY = "device_country"
        const val KEY_NOTIFY_HOUR = "notify_hour"
        const val KEY_NOTIFY_MINUTE = "notify_minute"
        const val DEFAULT_NOTIFY_HOUR = 9
        const val DEFAULT_NOTIFY_MINUTE = 0
        const val REDIRECT_URI = "de.waterme:/oauth2redirect"
        private const val TAG = "WaterMe"
    }
}
