package de.waterme

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import kotlinx.coroutines.launch

/** Every locale tag the app ships resources + catalogue support for. */
val appLanguageTags = listOf(
    "de" to "Deutsch",
    "en" to "English",
    "fr" to "Français",
    "es" to "Español",
    "zh" to "简体中文",
    "tl" to "Filipino (Tagalog)",
    "fil" to "Filipino",
    "it" to "Italiano",
    "nl" to "Nederlands",
    "pt" to "Português",
    "pt-BR" to "Português (Brasil)",
    "sv" to "Svenska",
    "ru" to "Русский",
    "pl" to "Polski",
    "uk" to "Українська",
    "cs" to "Čeština",
    "tr" to "Türkçe",
    "ja" to "日本語",
    "ko" to "한국어",
    "ar" to "العربية",
    "hi" to "हिन्दी",
    "id" to "Bahasa Indonesia",
    "vi" to "Tiếng Việt",
)

@Composable
fun SettingsDialog(
    repo: WaterMeRepository,
    version: String,
    themeMode: ThemeMode,
    currentLanguage: String,
    onThemeModeChange: (ThemeMode) -> Unit,
    onLanguageChange: (String) -> Unit,
    onCountryChange: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var country by remember { mutableStateOf("") }
    var showLanguages by remember { mutableStateOf(false) }
    var message by remember { mutableStateOf("") }

    LaunchedEffect(Unit) {
        try {
            country = repo.stats().optString("country", "")
        } catch (_: Exception) {
            // Settings are best-effort; the field stays editable.
        }
    }

    fun openNotificationSettings() {
        val intent = Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
            .putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName)
        context.startActivity(intent)
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        modifier = Modifier.fillMaxWidth(0.96f),
        properties = DialogProperties(usePlatformDefaultWidth = false),
        title = { Text(stringResource(R.string.action_settings)) },
        text = {
            Column(
                Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
            ) {
                // --- Language ---------------------------------------------
                Text(
                    stringResource(R.string.settings_language),
                    style = MaterialTheme.typography.titleMedium,
                )
                Row(verticalAlignment = androidx.compose.ui.Alignment.CenterVertically) {
                    Text(
                        appLanguageTags.firstOrNull { it.first == currentLanguage }?.second
                            ?: currentLanguage,
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.weight(1f),
                    )
                    TextButton(onClick = { showLanguages = !showLanguages }) {
                        Text(stringResource(R.string.settings_language_change))
                    }
                }
                if (showLanguages) {
                    Column(
                        Modifier
                            .fillMaxWidth()
                            .heightIn(max = 220.dp)
                            .verticalScroll(rememberScrollState())
                    ) {
                        appLanguageTags.forEach { (tag, label) ->
                            TextButton(
                                onClick = { onLanguageChange(tag) },
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Text(
                                    if (tag == currentLanguage) "✓ $label" else label,
                                    modifier = Modifier.fillMaxWidth(),
                                )
                            }
                        }
                    }
                }

                Spacer(Modifier.height(12.dp))

                // --- Country / climate ------------------------------------
                Text(
                    stringResource(R.string.settings_country),
                    style = MaterialTheme.typography.titleMedium,
                )
                OutlinedTextField(
                    value = country,
                    onValueChange = { country = it.uppercase() },
                    label = { Text(stringResource(R.string.settings_country)) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                Button(onClick = {
                    val code = country.trim().uppercase()
                    scope.launch {
                        try {
                            repo.configureClimate(code)
                            onCountryChange(code)
                            message = context.getString(R.string.sync_ok)
                        } catch (e: Exception) {
                            message = context.getString(R.string.error_generic, e.message ?: "")
                        }
                    }
                }) { Text(stringResource(R.string.action_apply)) }

                Spacer(Modifier.height(12.dp))

                // --- Theme -------------------------------------------------
                Text(
                    stringResource(R.string.settings_theme),
                    style = MaterialTheme.typography.titleMedium,
                )
                Row(Modifier.fillMaxWidth()) {
                    listOf(
                        ThemeMode.Light to stringResource(R.string.theme_light),
                        ThemeMode.Dark to stringResource(R.string.theme_dark),
                        ThemeMode.System to stringResource(R.string.theme_system),
                    ).forEach { (mode, label) ->
                        if (mode == themeMode) {
                            Button(
                                onClick = { onThemeModeChange(mode) },
                                modifier = Modifier
                                    .weight(1f)
                                    .padding(horizontal = 2.dp),
                            ) { Text(label) }
                        } else {
                            TextButton(
                                onClick = { onThemeModeChange(mode) },
                                modifier = Modifier.weight(1f),
                            ) { Text(label) }
                        }
                    }
                }

                Spacer(Modifier.height(12.dp))

                // --- Notifications -----------------------------------------
                TextButton(onClick = ::openNotificationSettings) {
                    Text(stringResource(R.string.settings_notifications))
                }

                Spacer(Modifier.height(12.dp))

                // --- About -------------------------------------------------
                Text(
                    stringResource(R.string.settings_about),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    stringResource(R.string.settings_version, version),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                if (message.isNotEmpty()) {
                    Text(
                        message,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(top = 8.dp),
                    )
                }
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) }
        },
    )
}

/**
 * ISO country for the climate model: a user override wins, then the device
 * country captured before any language switch (a language-only tag has no
 * region), then the current locale as a last resort.
 */
fun effectiveCountry(context: Context): String {
    val prefs = context.getSharedPreferences(MainActivity.PREFS, Context.MODE_PRIVATE)
    return prefs.getString(MainActivity.KEY_COUNTRY, null)?.takeIf { it.isNotBlank() }
        ?: prefs.getString(MainActivity.KEY_DEVICE_COUNTRY, null)?.takeIf { it.isNotBlank() }
        ?: deviceCountry(context)
}
