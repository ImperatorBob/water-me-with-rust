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

    /** Plant id from a scanned QR label; consumed by PlantListScreen. */
    private var pendingPlantId by mutableStateOf<String?>(null)

    private val prefs by lazy { getSharedPreferences(PREFS, Context.MODE_PRIVATE) }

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
                WaterMeWidget.requestUpdate(applicationContext)
            } catch (e: Exception) {
                Log.w(TAG, "climate setup: ${e.message}")
            }
        }

        val onboardingDoneAtStart = prefs.getBoolean(KEY_ONBOARDING_DONE, false)
        if (onboardingDoneAtStart) maybeRequestNotificationPermission()

        intent?.data?.let(::handleRedirect)

        setContent {
            var themeMode by remember { mutableStateOf(readThemeMode()) }
            var showSettings by remember { mutableStateOf(false) }
            var onboardingDone by remember { mutableStateOf(onboardingDoneAtStart) }
            var showOnboarding by remember { mutableStateOf(!onboardingDoneAtStart) }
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
            // Bumped only when country or USDA zone changes: the frost warning
            // must be shown again for existing outdoor plants.
            var climateEpoch by remember { mutableStateOf(0) }
            // Bumped when settings alter stored plant data so the list pushes it
            // to the connected sync folder.
            var autoSyncEpoch by remember { mutableStateOf(0) }

            WaterMeTheme(themeMode) {
                if (showOnboarding) {
                    OnboardingScreen(
                        onDone = {
                            val firstLaunch = !onboardingDone
                            prefs.edit().putBoolean(KEY_ONBOARDING_DONE, true).apply()
                            onboardingDone = true
                            showOnboarding = false
                            // Ask for notification permission after the intro
                            // instead of popping over the first page.
                            if (firstLaunch) maybeRequestNotificationPermission()
                        },
                    )
                } else {
                    Surface(
                        modifier = Modifier.fillMaxSize(),
                        color = MaterialTheme.colorScheme.background,
                    ) {
                        PlantListScreen(
                            repo = repo,
                            country = country,
                            month = currentMonth(),
                            onSettings = { showSettings = true },
                            settingsEpoch = settingsEpoch,
                            climateEpoch = climateEpoch,
                            autoSyncEpoch = autoSyncEpoch,
                            openPlantId = pendingPlantId,
                            onOpenPlantHandled = { pendingPlantId = null },
                        )
                    }
                }

                if (showSettings && !showOnboarding) {
                    SettingsDialog(
                        repo = repo,
                        version = repo.version(),
                        themeMode = themeMode,
                        currentLanguage = languageTag,
                        onThemeModeChange = { mode ->
                            prefs.edit().putString(KEY_THEME, mode.name.lowercase()).apply()
                            themeMode = mode
                        },
                        onLanguageChange = { tag ->
                            prefs.edit().putString(KEY_LANGUAGE, tag).apply()
                            WaterMeWidget.requestUpdate(applicationContext)
                            recreate()
                        },
                        onShowOnboarding = {
                            showSettings = false
                            showOnboarding = true
                        },
                        onCountryChange = { code ->
                            prefs.edit().putString(KEY_COUNTRY, code).apply()
                            country = if (code.isBlank()) {
                                effectiveCountry(this@MainActivity)
                            } else {
                                code
                            }
                            settingsEpoch++
                            climateEpoch++
                            autoSyncEpoch++
                        },
                        onUsdaZoneChange = {
                            // Zone change affects warnings, not intervals.
                            settingsEpoch++
                            climateEpoch++
                            autoSyncEpoch++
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
                            WaterMeApplication.ensureReminderScheduled(
                                applicationContext, timeChanged = true
                            )
                        },
                        onDataChanged = {
                            settingsEpoch++
                        },
                        onLocalDataChanged = {
                            settingsEpoch++
                            autoSyncEpoch++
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

    private fun maybeRequestNotificationPermission() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS)
            != PackageManager.PERMISSION_GRANTED
        ) {
            requestNotifications.launch(Manifest.permission.POST_NOTIFICATIONS)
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
                WaterMeWidget.requestUpdate(applicationContext)
            } catch (e: Exception) {
                Log.w(TAG, "schedule refresh: ${e.message}")
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        intent.data?.let(::handleRedirect)
    }

    /**
     * Deep links: `de.waterme://plant/<id>` from a scanned QR label opens the
     * plant detail view; `de.waterme:/oauth2redirect?code=...&state=...`
     * remains the optional OAuth redirect.
     */
    private fun handleRedirect(uri: Uri) {
        val plantId = when {
            uri.host == "plant" -> uri.lastPathSegment
            uri.pathSegments.firstOrNull() == "plant" -> uri.pathSegments.getOrNull(1)
            else -> null
        }
        if (!plantId.isNullOrBlank()) {
            pendingPlantId = plantId
            return
        }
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
        const val KEY_SYNC_FOLDER_URI = "sync_folder_uri"
        const val KEY_SYNC_PHOTOS = "sync_photos"
        const val KEY_ONBOARDING_DONE = "onboarding_done"
        const val DEFAULT_NOTIFY_HOUR = 9
        const val DEFAULT_NOTIFY_MINUTE = 0
        const val REDIRECT_URI = "de.waterme:/oauth2redirect"
        private const val TAG = "WaterMe"
    }
}
