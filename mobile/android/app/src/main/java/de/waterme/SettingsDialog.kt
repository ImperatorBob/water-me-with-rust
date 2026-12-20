package de.waterme

import android.app.DatePickerDialog
import android.app.TimePickerDialog
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings
import android.text.format.DateFormat
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.text.SimpleDateFormat
import java.time.LocalDate
import java.time.ZoneId
import java.util.Date
import java.util.Locale

/** GitHub Issues for missing species and bug reports. */
private const val ISSUES_URL = "https://github.com/ImperatorBob/water-me-with-rust/issues"
private const val ISSUES_NEW_URL = "https://github.com/ImperatorBob/water-me-with-rust/issues/new"
private const val ISSUE_LOG_MAX_CHARS = 4000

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

/** Curated country list covering all climate bands and both hemispheres. */
val climateCountries = listOf(
    "DE", "AT", "CH", "FR", "ES", "IT", "NL", "BE", "GB", "IE", "US", "CA",
    "AU", "NZ", "ZA", "AR", "BR", "CL", "PE", "MX", "IN", "ID", "SG", "TH",
    "CN", "JP", "KR", "VN", "PH", "AE", "SA", "EG", "MA", "NG", "KE", "RU",
    "SE", "NO", "FI", "DK", "PL", "CZ", "HU", "RO", "GR", "PT", "TR",
)

@Composable
fun SettingsDialog(
    repo: WaterMeRepository,
    version: String,
    themeMode: ThemeMode,
    currentLanguage: String,
    onThemeModeChange: (ThemeMode) -> Unit,
    onLanguageChange: (String) -> Unit,
    onShowOnboarding: () -> Unit,
    onCountryChange: (String) -> Unit,
    onUsdaZoneChange: () -> Unit,
    notificationHour: Int,
    notificationMinute: Int,
    onNotificationTimeChange: (Int, Int) -> Unit,
    onDataChanged: () -> Unit,
    onLocalDataChanged: () -> Unit,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var country by remember { mutableStateOf("") }
    var usdaZone by remember { mutableStateOf<Int?>(null) }
    var needsZone by remember { mutableStateOf(false) }
    var showZones by remember { mutableStateOf(false) }
    var showLanguages by remember { mutableStateOf(false) }
    var showCountries by remember { mutableStateOf(false) }
    var message by remember { mutableStateOf("") }
    var notificationMessage by remember { mutableStateOf("") }
    var backupMessage by remember { mutableStateOf("") }
    var widgetMessage by remember { mutableStateOf("") }
    var pauseUntil by remember { mutableStateOf<String?>(null) }
    var pauseSaving by remember { mutableStateOf(false) }
    var pauseMessage by remember { mutableStateOf("") }
    var sitterMessage by remember { mutableStateOf("") }
    var specialCareEnabled by remember { mutableStateOf(true) }
    var diaryEnabled by remember { mutableStateOf(false) }
    var extraFieldsEnabled by remember { mutableStateOf(false) }
    var showStats by remember { mutableStateOf(false) }
    var labelMessage by remember { mutableStateOf("") }
    var csvMessage by remember { mutableStateOf("") }
    var pendingLabelMode by remember { mutableStateOf(LabelExportMode.Text) }
    var showLightMeter by remember { mutableStateOf(false) }
    var lightMeterPlants by remember { mutableStateOf<List<PlantLightNeed>>(emptyList()) }

    LaunchedEffect(Unit) {
        try {
            val stats = repo.stats()
            country = stats.optString("country", "")
            specialCareEnabled = stats.optBoolean("special_care_enabled", true)
            diaryEnabled = stats.optBoolean("diary_enabled", false)
            extraFieldsEnabled = stats.optBoolean("extra_fields_enabled", false)
            needsZone = stats.optBoolean("needs_zone", false)
            if (stats.has("usda_zone") && !stats.isNull("usda_zone")) {
                usdaZone = stats.optInt("usda_zone")
            }
            pauseUntil = if (stats.has("care_pause_until") && !stats.isNull("care_pause_until")) {
                stats.optString("care_pause_until").takeIf { it.isNotBlank() }
            } else {
                null
            }
        } catch (_: Exception) {
            // Settings are best-effort; fields stay editable.
        }
    }

    fun openNotificationSettings() {
        val intent = Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS)
            .putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName)
        context.startActivity(intent)
    }

    fun showTimePicker() {
        TimePickerDialog(
            context,
            { _, hour, minute -> onNotificationTimeChange(hour, minute) },
            notificationHour,
            notificationMinute,
            DateFormat.is24HourFormat(context),
        ).show()
    }

    fun suggestedBackupName(): String =
        "water-me-backup-" +
            SimpleDateFormat("yyyyMMdd-HHmm", Locale.US).format(Date()) +
            ".json"

    fun suggestedSitterName(): String =
        "water-me-sitter-" +
            SimpleDateFormat("yyyyMMdd", Locale.US).format(Date()) +
            ".pdf"

    fun suggestedCsvName(): String =
        "water-me-plants-" +
            SimpleDateFormat("yyyyMMdd", Locale.US).format(Date()) +
            ".csv"

    fun applySpecialCare(enabled: Boolean) {
        specialCareEnabled = enabled
        scope.launch {
            try {
                repo.configureSpecialCare(enabled)
                WaterMeWidget.requestUpdate(context)
                onDataChanged()
                runCatching { DueNotifications.refresh(context, repo) }
            } catch (e: Exception) {
                specialCareEnabled = !enabled
                message = context.getString(R.string.error_generic, e.message ?: "")
            }
        }
    }

    fun applyDiary(enabled: Boolean) {
        diaryEnabled = enabled
        scope.launch {
            try {
                repo.configureDiary(enabled)
                onDataChanged()
            } catch (e: Exception) {
                diaryEnabled = !enabled
                message = context.getString(R.string.error_generic, e.message ?: "")
            }
        }
    }

    fun applyExtraFields(enabled: Boolean) {
        extraFieldsEnabled = enabled
        scope.launch {
            try {
                repo.configureExtraFields(enabled)
                onDataChanged()
            } catch (e: Exception) {
                extraFieldsEnabled = !enabled
                message = context.getString(R.string.error_generic, e.message ?: "")
            }
        }
    }

    fun openLightMeter() {
        showLightMeter = true
        scope.launch {
            try {
                val array = repo.plants()
                lightMeterPlants = (0 until array.length()).mapNotNull { index ->
                    val plant = array.optJSONObject(index) ?: return@mapNotNull null
                    PlantLightNeed(
                        name = plant.optString("name"),
                        light = plant.optString("light", "indirect"),
                    )
                }
            } catch (_: Exception) {
                lightMeterPlants = emptyList()
            }
        }
    }

    fun applyPause(until: String?) {
        if (pauseSaving) return
        pauseSaving = true
        scope.launch {
            try {
                val result = repo.configureCarePause(until)
                pauseUntil = if (result.has("care_pause_until") &&
                    !result.isNull("care_pause_until")
                ) {
                    result.optString("care_pause_until").takeIf { it.isNotBlank() }
                } else {
                    null
                }
                pauseMessage = context.getString(
                    if (until.isNullOrBlank()) R.string.pause_ended else R.string.pause_saved
                )
                // Pausing care also removes any visible reminder notifications.
                DueNotifications.cancelAll(context)
                WaterMeWidget.requestUpdate(context)
                onDataChanged()
            } catch (e: Exception) {
                pauseMessage = context.getString(R.string.error_generic, e.message ?: "")
            } finally {
                pauseSaving = false
            }
        }
    }

    fun showPausePicker() {
        val today = LocalDate.now()
        val initial = pauseUntil?.let { runCatching { LocalDate.parse(it) }.getOrNull() }
            ?: today.plusDays(7)
        val picker = DatePickerDialog(
            context,
            { _, year, month, day ->
                applyPause(LocalDate.of(year, month + 1, day).toString())
            },
            initial.year,
            initial.monthValue - 1,
            initial.dayOfMonth,
        )
        picker.datePicker.minDate = today.plusDays(1)
            .atStartOfDay(ZoneId.systemDefault()).toInstant().toEpochMilli()
        picker.show()
    }

    val exportSitter = rememberLauncherForActivityResult(
        ActivityResultContracts.CreateDocument("application/pdf")
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            try {
                val pdf = buildPlantSitterPdf(context, repo)
                withContext(Dispatchers.IO) {
                    context.contentResolver.openOutputStream(uri)?.use { out ->
                        out.write(pdf)
                    } ?: error("No output stream")
                }
                sitterMessage = context.getString(R.string.sitter_export_ok)
            } catch (e: Exception) {
                sitterMessage = context.getString(R.string.error_generic, e.message ?: "")
            }
        }
    }

    // Printable plant labels (text or QR) independent of the extra-fields
    // switch; QR labels deep-link into the plant detail view.
    val exportLabels = rememberLauncherForActivityResult(
        ActivityResultContracts.CreateDocument("application/pdf")
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            try {
                val mode = pendingLabelMode
                val pdf = buildPlantLabelsPdf(context, repo, mode)
                withContext(Dispatchers.IO) {
                    context.contentResolver.openOutputStream(uri)?.use { out ->
                        out.write(pdf)
                    } ?: error("No output stream")
                }
                labelMessage = context.getString(R.string.labels_export_ok)
            } catch (e: Exception) {
                labelMessage = context.getString(R.string.error_generic, e.message ?: "")
            }
        }
    }

    val exportCsv = rememberLauncherForActivityResult(
        ActivityResultContracts.CreateDocument("text/csv")
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            try {
                val csv = repo.exportPlantsCsv()
                withContext(Dispatchers.IO) {
                    context.contentResolver.openOutputStream(uri)?.use { out ->
                        out.write(csv.toByteArray(Charsets.UTF_8))
                    } ?: error("No output stream")
                }
                csvMessage = context.getString(R.string.csv_export_ok)
            } catch (e: Exception) {
                csvMessage = context.getString(R.string.error_generic, e.message ?: "")
            }
        }
    }

    // Export writes the portable BackupBundle JSON through the system file
    // picker; import merges it back (nothing is deleted, events are deduped).
    val exportBackup = rememberLauncherForActivityResult(
        ActivityResultContracts.CreateDocument("application/json")
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            try {
                val json = repo.backupExport()
                withContext(Dispatchers.IO) {
                    context.contentResolver.openOutputStream(uri)?.use { out ->
                        out.write(json.toByteArray(Charsets.UTF_8))
                    } ?: error("No output stream")
                }
                backupMessage = context.getString(R.string.backup_export_ok)
            } catch (e: Exception) {
                backupMessage = context.getString(
                    R.string.backup_export_failed, e.message ?: ""
                )
            }
        }
    }

    val importBackup = rememberLauncherForActivityResult(
        ActivityResultContracts.OpenDocument()
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            try {
                val json = withContext(Dispatchers.IO) {
                    context.contentResolver.openInputStream(uri)?.bufferedReader()?.use {
                        it.readText()
                    } ?: error("No input stream")
                }
                val report = repo.backupImport(json)
                val conflicts = report.optJSONArray("conflicts")?.length() ?: 0
                backupMessage = context.getString(
                    R.string.backup_import_ok,
                    report.optInt("plants_added"),
                    report.optInt("plants_updated"),
                    report.optInt("events_added"),
                ) + if (conflicts > 0) {
                    " " + context.getString(R.string.backup_import_conflicts, conflicts)
                } else {
                    ""
                }
                onLocalDataChanged()
            } catch (e: Exception) {
                EventLog.append(
                    context,
                    "backup",
                    "import failed: ${e.message ?: e.javaClass.simpleName}",
                )
                backupMessage = context.getString(
                    R.string.backup_import_failed, e.message ?: ""
                )
            }
        }
    }

    // --- Cloud folder sync (Storage Access Framework) ----------------------
    val folderSync = remember { FolderSync(context) }
    var folderConnected by remember { mutableStateOf(folderSync.isConfigured()) }
    var folderLabel by remember { mutableStateOf(folderSync.folderName()) }
    var folderSyncing by remember { mutableStateOf(false) }
    var syncFolderMessage by remember { mutableStateOf("") }
    var syncPhotos by remember { mutableStateOf(folderSync.photosEnabled()) }

    fun syncFolderNow() {
        if (folderSyncing) return
        if (!folderSync.isConfigured()) {
            syncFolderMessage = context.getString(R.string.sync_folder_no_folder)
            return
        }
        folderSyncing = true
        scope.launch {
            try {
                val result = folderSync.sync(repo)
                val conflictsSuffix = if (result.conflicts.isNotEmpty()) {
                    " " + context.getString(
                        R.string.backup_import_conflicts, result.conflicts.size
                    )
                } else {
                    ""
                }
                val photoSuffix = if (result.photosUploaded + result.photosDownloaded > 0) {
                    " " + context.getString(
                        R.string.sync_folder_photos,
                        result.photosUploaded,
                        result.photosDownloaded,
                    )
                } else {
                    ""
                }
                val photoErrorSuffix = if (result.photoErrors.isNotEmpty()) {
                    " " + context.getString(
                        R.string.sync_folder_photo_errors,
                        result.photoErrors.joinToString("; "),
                    )
                } else {
                    ""
                }
                syncFolderMessage = context.getString(
                    R.string.sync_folder_synced,
                    result.plantsAdded,
                    result.plantsUpdated,
                    result.eventsAdded,
                ) + photoSuffix + conflictsSuffix + photoErrorSuffix
                onDataChanged()
            } catch (e: Exception) {
                EventLog.append(context, "sync", "failed: ${e.message ?: e.javaClass.simpleName}")
                syncFolderMessage = context.getString(R.string.sync_error, e.message ?: "")
            } finally {
                folderSyncing = false
            }
        }
    }

    val pickSyncFolder = rememberLauncherForActivityResult(
        ActivityResultContracts.OpenDocumentTree()
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        folderSync.connect(uri)
        folderConnected = true
        folderLabel = folderSync.folderName()
        syncFolderNow()
    }

    /** Pin the home-screen widget (or explain how to add it manually). */
    fun addWidget() {
        val pinned = WaterMeWidget.requestPin(context)
        widgetMessage = if (pinned) {
            WaterMeWidget.requestUpdate(context)
            context.getString(R.string.widget_pin_opened)
        } else {
            context.getString(R.string.widget_pin_unsupported)
        }
    }

    /** Open the repo's Issues page in the browser. */
    fun openIssues() {
        try {
            context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(ISSUES_URL)))
        } catch (e: Exception) {
            message = context.getString(R.string.error_generic, e.message ?: "")
        }
    }

    fun copyLogToClipboard(text: String): Boolean {
        val clipboard = context.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
            ?: return false
        return runCatching {
            clipboard.setPrimaryClip(ClipData.newPlainText("water-me-log", text))
        }.isSuccess
    }

    /** Copy the local event log (plus device header) to the clipboard. */
    fun copyLog() {
        if (EventLog.read(context).isBlank()) {
            message = context.getString(R.string.report_log_empty)
            return
        }
        val text = EventLog.diagnostics(context, version)
        message = if (copyLogToClipboard(text)) {
            context.getString(R.string.report_log_copied)
        } else {
            context.getString(R.string.error_generic, "clipboard")
        }
    }

    /**
     * Open a new GitHub issue with the diagnostics prefilled into the body and
     * also copy the full text to the clipboard (the URL body is capped to keep
     * the link short; the clipboard keeps everything).
     */
    fun openIssueWithLog() {
        val hasLog = EventLog.read(context).isNotBlank()
        if (!hasLog) {
            message = context.getString(R.string.report_log_empty)
            openIssues()
            return
        }
        val text = EventLog.diagnostics(context, version)
        copyLogToClipboard(text)
        // Keep the newest entries when the URL body has to be shortened: the
        // most recent sync errors are what matters for a bug report.
        val body = if (text.length <= ISSUE_LOG_MAX_CHARS) {
            text
        } else {
            val tail = text.takeLast(ISSUE_LOG_MAX_CHARS)
            val lineStart = tail.indexOf('\n')
            val trimmed = if (lineStart >= 0 && lineStart < tail.length - 1) {
                tail.substring(lineStart + 1)
            } else {
                tail
            }
            context.getString(R.string.report_log_truncated) + "\n" + trimmed
        }
        val uri = Uri.parse(ISSUES_NEW_URL).buildUpon()
            .appendQueryParameter("body", body)
            .build()
        try {
            context.startActivity(Intent(Intent.ACTION_VIEW, uri))
            message = context.getString(R.string.report_log_copied)
        } catch (e: Exception) {
            message = context.getString(R.string.error_generic, e.message ?: "")
        }
    }

    fun applyCountry(code: String) {
        scope.launch {
            try {
                // Empty code = back to the device country.
                val chosen = code.ifBlank { effectiveCountry(context) }
                val result = repo.configureClimate(chosen)
                onCountryChange(code)
                country = chosen
                needsZone = result.optBoolean("needs_zone", false)
                usdaZone = if (result.has("usda_zone") && !result.isNull("usda_zone")) {
                    result.optInt("usda_zone")
                } else {
                    null
                }
                showCountries = false
                message = context.getString(R.string.sync_ok)
            } catch (e: Exception) {
                message = context.getString(R.string.error_generic, e.message ?: "")
            }
        }
    }

    fun applyZone(zone: Int?) {
        scope.launch {
            try {
                repo.configureUsdaZone(zone)
                usdaZone = zone
                showZones = false
                // The frost verdict for existing outdoor plants may have
                // changed: the list shows the warning again.
                onUsdaZoneChange()
            } catch (e: Exception) {
                message = context.getString(R.string.error_generic, e.message ?: "")
            }
        }
    }

    val displayLocale = Locale.forLanguageTag(currentLanguage)
    val maxTextHeight = (LocalConfiguration.current.screenHeightDp * 0.58f).dp

    AlertDialog(
        onDismissRequest = onDismiss,
        modifier = Modifier.fillMaxWidth(0.95f),
        properties = DialogProperties(usePlatformDefaultWidth = false),
        title = { Text(stringResource(R.string.action_settings)) },
        text = {
            Column(
                Modifier
                    .fillMaxWidth()
                    .heightIn(max = maxTextHeight)
                    .verticalScroll(rememberScrollState())
            ) {
                // --- Language ---------------------------------------------
                Text(
                    stringResource(R.string.settings_language),
                    style = MaterialTheme.typography.titleMedium,
                )
                Row(verticalAlignment = Alignment.CenterVertically) {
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
                            .heightIn(max = 200.dp)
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

                // --- Country / climate region (picker, no free text) --------
                Text(
                    stringResource(R.string.settings_country),
                    style = MaterialTheme.typography.titleMedium,
                )
                TextButton(onClick = { showCountries = !showCountries }) {
                    val label = if (country.isBlank()) {
                        stringResource(R.string.settings_country_auto)
                    } else {
                        Locale("", country).getDisplayName(displayLocale) + " ($country)"
                    }
                    Text(label)
                }
                if (showCountries) {
                    Column(
                        Modifier
                            .fillMaxWidth()
                            .heightIn(max = 200.dp)
                            .verticalScroll(rememberScrollState())
                    ) {
                        TextButton(
                            onClick = { applyCountry("") },
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Text(
                                stringResource(R.string.settings_country_auto),
                                modifier = Modifier.fillMaxWidth(),
                            )
                        }
                        climateCountries.forEach { code ->
                            TextButton(
                                onClick = { applyCountry(code) },
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                val label =
                                    Locale("", code).getDisplayName(displayLocale) + " ($code)"
                                Text(
                                    if (code == country) "✓ $label" else label,
                                    modifier = Modifier.fillMaxWidth(),
                                )
                            }
                        }
                    }
                }

                Spacer(Modifier.height(12.dp))

                // --- Winter hardiness zone (only for very varied countries) --
                // A single country value is meaningless for the US, Canada,
                // Australia, China and Russia, so the app asks once for the
                // USDA zone instead of guessing. The hint explains why.
                if (needsZone) {
                    Text(
                        stringResource(R.string.settings_zone),
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(
                            usdaZone?.let {
                                stringResource(R.string.settings_zone_value, it)
                            } ?: stringResource(R.string.settings_zone_missing),
                            style = MaterialTheme.typography.bodyMedium,
                            modifier = Modifier.weight(1f),
                        )
                        TextButton(onClick = { showZones = !showZones }) {
                            Text(stringResource(R.string.action_select))
                        }
                    }
                    Text(
                        stringResource(R.string.settings_zone_hint),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    if (showZones) {
                        Column(
                            Modifier
                                .fillMaxWidth()
                                .heightIn(max = 200.dp)
                                .verticalScroll(rememberScrollState())
                        ) {
                            (3..12).forEach { zone ->
                                TextButton(
                                    onClick = { applyZone(zone) },
                                    modifier = Modifier.fillMaxWidth(),
                                ) {
                                    val label = stringResource(R.string.settings_zone_value, zone)
                                    Text(
                                        if (zone == usdaZone) "✓ $label" else label,
                                        modifier = Modifier.fillMaxWidth(),
                                    )
                                }
                            }
                        }
                    }

                    Spacer(Modifier.height(12.dp))
                }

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

                // --- Notifications + cloud ---------------------------------
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(
                            stringResource(R.string.settings_notification_time),
                            style = MaterialTheme.typography.titleMedium,
                        )
                        Text(
                            stringResource(R.string.settings_notification_time_hint),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    TextButton(onClick = ::showTimePicker) {
                        Text(
                            String.format(
                                Locale.US, "%02d:%02d", notificationHour, notificationMinute
                            )
                        )
                    }
                }
                val notificationsBlocked = DueNotifications.isBlocked(context)
                if (notificationsBlocked) {
                    Text(
                        stringResource(R.string.settings_notification_blocked),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.error,
                    )
                } else {
                    val nextLabel = java.text.DateFormat.getDateTimeInstance(
                        java.text.DateFormat.MEDIUM,
                        java.text.DateFormat.SHORT,
                        Locale.getDefault(),
                    ).format(Date(ReminderAlarm.nextTriggerAt(notificationHour, notificationMinute)))
                    Text(
                        stringResource(R.string.settings_notification_next, nextLabel),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                Row(verticalAlignment = Alignment.CenterVertically) {
                    TextButton(onClick = ::openNotificationSettings) {
                        Text(stringResource(R.string.settings_notifications))
                    }
                    TextButton(
                        onClick = {
                            notificationMessage = if (DueNotifications.postTest(context)) {
                                context.getString(R.string.settings_notification_test_sent)
                            } else {
                                context.getString(R.string.settings_notification_blocked)
                            }
                        }
                    ) {
                        Text(stringResource(R.string.settings_notification_test))
                    }
                }
                if (notificationMessage.isNotBlank()) {
                    Text(
                        notificationMessage,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }

                Spacer(Modifier.height(12.dp))

                // --- Light meter (#18) -------------------------------------
                Text(
                    stringResource(R.string.settings_light_meter),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    stringResource(R.string.settings_light_meter_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                TextButton(onClick = ::openLightMeter) {
                    Text(stringResource(R.string.action_light_meter))
                }

                Spacer(Modifier.height(12.dp))

                // --- Special Care: watering-only vs. extra tasks ------------
                Text(
                    stringResource(R.string.action_special_care),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    stringResource(R.string.settings_special_care_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        stringResource(R.string.settings_special_care_toggle),
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.weight(1f),
                    )
                    Switch(
                        checked = specialCareEnabled,
                        onCheckedChange = ::applySpecialCare,
                    )
                }

                Spacer(Modifier.height(12.dp))

                // --- Plant diary (#15): off by default ----------------------
                Text(
                    stringResource(R.string.settings_diary_title),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    stringResource(R.string.settings_diary_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        stringResource(R.string.settings_diary_toggle),
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.weight(1f),
                    )
                    Switch(
                        checked = diaryEnabled,
                        onCheckedChange = ::applyDiary,
                    )
                }

                Spacer(Modifier.height(12.dp))

                // --- Optional collection fields + statistics (#20) ---------
                Text(
                    stringResource(R.string.settings_extra_fields_title),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    stringResource(R.string.settings_extra_fields_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        stringResource(R.string.settings_extra_fields_toggle),
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.weight(1f),
                    )
                    Switch(
                        checked = extraFieldsEnabled,
                        onCheckedChange = ::applyExtraFields,
                    )
                }
                if (extraFieldsEnabled) {
                    TextButton(onClick = { showStats = true }) {
                        Text(stringResource(R.string.action_show_stats))
                    }
                }

                Spacer(Modifier.height(12.dp))

                // --- Vacation / care pause ---------------------------------
                Text(
                    stringResource(R.string.settings_pause),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    stringResource(R.string.settings_pause_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Text(
                    pauseUntil?.let {
                        stringResource(
                            R.string.settings_pause_active,
                            formatDateValue(context, it) ?: it,
                        )
                    } ?: stringResource(R.string.settings_pause_inactive),
                    style = MaterialTheme.typography.bodyMedium,
                )
                Row(Modifier.fillMaxWidth()) {
                    TextButton(
                        onClick = ::showPausePicker,
                        enabled = !pauseSaving,
                        modifier = Modifier.weight(1f),
                    ) {
                        Text(
                            stringResource(
                                if (pauseUntil != null) R.string.action_pause_change
                                else R.string.action_pause_plan
                            )
                        )
                    }
                    if (pauseUntil != null) {
                        TextButton(
                            onClick = { applyPause(null) },
                            enabled = !pauseSaving,
                            modifier = Modifier.weight(1f),
                        ) { Text(stringResource(R.string.action_pause_end)) }
                    }
                }
                if (pauseMessage.isNotEmpty()) {
                    Text(
                        pauseMessage,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }

                Spacer(Modifier.height(12.dp))

                // --- Plant sitter guide ------------------------------------
                Text(
                    stringResource(R.string.settings_sitter),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    stringResource(R.string.settings_sitter_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                TextButton(onClick = { exportSitter.launch(suggestedSitterName()) }) {
                    Text(stringResource(R.string.action_sitter_export))
                }
                if (sitterMessage.isNotEmpty()) {
                    Text(
                        sitterMessage,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }

                Spacer(Modifier.height(12.dp))

                // --- Printable plant labels (#20): always available --------
                Text(
                    stringResource(R.string.settings_labels_title),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    stringResource(R.string.settings_labels_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Row(Modifier.fillMaxWidth()) {
                    TextButton(
                        onClick = {
                            pendingLabelMode = LabelExportMode.Text
                            exportLabels.launch(suggestedLabelsName(LabelExportMode.Text))
                        },
                        modifier = Modifier.weight(1f),
                    ) { Text(stringResource(R.string.action_export_labels)) }
                    TextButton(
                        onClick = {
                            pendingLabelMode = LabelExportMode.Qr
                            exportLabels.launch(suggestedLabelsName(LabelExportMode.Qr))
                        },
                        modifier = Modifier.weight(1f),
                    ) { Text(stringResource(R.string.action_export_qr_labels)) }
                }
                if (labelMessage.isNotEmpty()) {
                    Text(
                        labelMessage,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }

                Spacer(Modifier.height(12.dp))

                // --- Home-screen widget ------------------------------------
                Text(
                    stringResource(R.string.settings_widget),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    stringResource(R.string.settings_widget_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                TextButton(onClick = ::addWidget) {
                    Text(stringResource(R.string.action_add_widget))
                }
                if (widgetMessage.isNotEmpty()) {
                    Text(
                        widgetMessage,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }

                Spacer(Modifier.height(12.dp))

                // --- Cloud sync via a user-picked folder (SAF) --------------
                Text(
                    stringResource(R.string.settings_sync_folder),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    stringResource(R.string.sync_folder_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(
                            stringResource(R.string.settings_sync_photos),
                            style = MaterialTheme.typography.bodyMedium,
                        )
                        Text(
                            stringResource(R.string.settings_sync_photos_hint),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    Switch(
                        checked = syncPhotos,
                        onCheckedChange = { checked ->
                            syncPhotos = checked
                            folderSync.setPhotosEnabled(checked)
                            if (folderConnected) syncFolderNow()
                        },
                    )
                }
                Text(
                    if (folderConnected) {
                        stringResource(
                            R.string.sync_folder_connected,
                            folderLabel ?: "",
                        )
                    } else {
                        stringResource(R.string.sync_folder_none)
                    },
                    style = MaterialTheme.typography.bodyMedium,
                )
                Row(Modifier.fillMaxWidth()) {
                    TextButton(
                        onClick = { pickSyncFolder.launch(null) },
                        enabled = !folderSyncing,
                        modifier = Modifier.weight(1f),
                    ) { Text(stringResource(R.string.sync_folder_connect)) }
                    if (folderConnected) {
                        TextButton(
                            onClick = { syncFolderNow() },
                            enabled = !folderSyncing,
                            modifier = Modifier.weight(1f),
                        ) {
                            if (folderSyncing) {
                                CircularProgressIndicator(
                                    modifier = Modifier.size(18.dp),
                                    strokeWidth = 2.dp,
                                )
                            } else {
                                Text(stringResource(R.string.action_sync))
                            }
                        }
                    }
                }
                if (folderConnected) {
                    TextButton(
                        enabled = !folderSyncing,
                        onClick = {
                            folderSync.disconnect()
                            folderConnected = false
                            folderLabel = null
                            syncFolderMessage = context.getString(R.string.sync_folder_removed)
                        },
                    ) { Text(stringResource(R.string.sync_folder_disconnect)) }
                }
                if (syncFolderMessage.isNotEmpty()) {
                    Text(
                        syncFolderMessage,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }

                Spacer(Modifier.height(12.dp))

                // --- Backup: export / import JSON -------------------------
                Text(
                    stringResource(R.string.settings_backup),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    stringResource(R.string.settings_backup_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Row(Modifier.fillMaxWidth()) {
                    TextButton(
                        onClick = { exportBackup.launch(suggestedBackupName()) },
                        modifier = Modifier.weight(1f),
                    ) { Text(stringResource(R.string.action_export)) }
                    TextButton(
                        onClick = {
                            importBackup.launch(
                                arrayOf(
                                    "application/json",
                                    "text/plain",
                                    "application/octet-stream",
                                )
                            )
                        },
                        modifier = Modifier.weight(1f),
                    ) { Text(stringResource(R.string.action_import)) }
                }
                if (backupMessage.isNotEmpty()) {
                    Text(
                        backupMessage,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }

                Spacer(Modifier.height(8.dp))
                Text(
                    stringResource(R.string.settings_csv_title),
                    style = MaterialTheme.typography.titleMedium,
                )
                Text(
                    stringResource(R.string.settings_csv_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                TextButton(onClick = { exportCsv.launch(suggestedCsvName()) }) {
                    Text(stringResource(R.string.action_export_csv))
                }
                if (csvMessage.isNotEmpty()) {
                    Text(
                        csvMessage,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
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
                TextButton(
                    onClick = onShowOnboarding,
                    modifier = Modifier.padding(top = 6.dp),
                ) { Text(stringResource(R.string.settings_onboarding)) }
                Text(
                    stringResource(R.string.report_log_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(top = 4.dp),
                )
                Button(
                    onClick = ::openIssues,
                    modifier = Modifier.padding(top = 4.dp),
                ) { Text(stringResource(R.string.report_issue)) }
                Row(verticalAlignment = Alignment.CenterVertically) {
                    TextButton(onClick = ::openIssueWithLog) {
                        Text(stringResource(R.string.report_issue_with_log))
                    }
                    TextButton(onClick = ::copyLog) {
                        Text(stringResource(R.string.report_copy_log))
                    }
                }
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

    if (showLightMeter) {
        LightMeterDialog(
            plants = lightMeterPlants,
            onDismiss = { showLightMeter = false },
        )
    }

    if (showStats) {
        CollectionStatsDialog(
            repo = repo,
            onDismiss = { showStats = false },
        )
    }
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
