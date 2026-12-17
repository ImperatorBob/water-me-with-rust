package de.waterme

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import org.json.JSONObject
import java.io.File
import android.util.Log

private const val AUTO_SYNC_DELAY_MS = 2_000L

private enum class SortMode { Default, Due, IntervalShort, IntervalLong }

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PlantListScreen(
    repo: WaterMeRepository,
    country: String,
    month: Int,
    onSettings: () -> Unit,
    settingsEpoch: Int = 0,
    climateEpoch: Int = 0,
    autoSyncEpoch: Int = 0,
) {
    val context = LocalContext.current
    var plants by remember { mutableStateOf<List<JSONObject>>(emptyList()) }
    var schedule by remember { mutableStateOf<Map<String, JSONObject>>(emptyMap()) }
    var due by remember { mutableStateOf(0) }
    var dueIds by remember { mutableStateOf<Set<String>>(emptySet()) }
    var fertilizerDue by remember { mutableStateOf(0) }
    var pauseUntil by remember { mutableStateOf("") }
    var message by remember { mutableStateOf("") }
    var syncing by remember { mutableStateOf(false) }
    var conflicts by remember { mutableStateOf<List<String>>(emptyList()) }
    var showAdd by remember { mutableStateOf(false) }
    var detailPlant by remember { mutableStateOf<JSONObject?>(null) }
    var editPlant by remember { mutableStateOf<JSONObject?>(null) }
    var snoozeTarget by remember { mutableStateOf<JSONObject?>(null) }
    var sortMode by remember { mutableStateOf(SortMode.Default) }
    // Tapping the already selected sort option a second time flips the order.
    var sortReversed by remember { mutableStateOf(false) }
    var roomFilter by remember { mutableStateOf<String?>(null) }
    var dueOnly by remember { mutableStateOf(false) }
    var query by remember { mutableStateOf("") }
    // One round of nudges per app session: the pop-up walks through the
    // proposals once, then waits for the next start, so it never nags.
    var trendQueue by remember { mutableStateOf<List<JSONObject>>(emptyList()) }
    var trendsFetched by remember { mutableStateOf(false) }
    // Frost warnings for year-round outdoor plants, shown once per session.
    var warnings by remember { mutableStateOf<List<JSONObject>>(emptyList()) }
    var warningsAcknowledged by remember { mutableStateOf(false) }
    // Minimal toolbar: search field, filter list and sort list stay collapsed
    // until the user taps the magnifier, the current filter or the arrow.
    var searchOpen by remember { mutableStateOf(false) }
    var filtersOpen by remember { mutableStateOf(false) }
    var sortOpen by remember { mutableStateOf(false) }
    val searchFocus = remember { FocusRequester() }
    val scope = rememberCoroutineScope()
    val snackbarHostState = remember { SnackbarHostState() }
    val folderSync = remember { FolderSync(context) }
    val syncMutex = remember { Mutex() }
    var autoSyncPending by remember { mutableStateOf(false) }
    var autoSyncJob by remember { mutableStateOf<Job?>(null) }

    LaunchedEffect(searchOpen) {
        if (searchOpen) runCatching { searchFocus.requestFocus() }
    }

    fun chooseSort(mode: SortMode) {
        if (sortMode != mode) {
            sortMode = mode
            sortReversed = false
            return
        }
        // Second tap on the same option flips the order. The two interval
        // options are each other's reverse and already say so in their label.
        when (mode) {
            SortMode.IntervalShort -> sortMode = SortMode.IntervalLong
            SortMode.IntervalLong -> sortMode = SortMode.IntervalShort
            SortMode.Default, SortMode.Due -> sortReversed = !sortReversed
        }
    }

    // Captured once so they can be used inside coroutine callbacks.
    val conflictTitle = stringResource(R.string.conflict_title)
    val acknowledge = stringResource(R.string.action_acknowledge)
    val filterAll = stringResource(R.string.filter_all)
    val filterDue = stringResource(R.string.filter_due)
    val searchPlants = stringResource(R.string.search_plants)
    val snoozeLabel = stringResource(R.string.action_snooze)
    val sortDefault = stringResource(R.string.sort_default)
    val sortDue = stringResource(R.string.sort_due)
    val sortIntervalShort = stringResource(R.string.sort_interval_short)
    val sortIntervalLong = stringResource(R.string.sort_interval_long)

    suspend fun reload() {
        try {
            val array = repo.plants()
            plants = (0 until array.length()).map { array.getJSONObject(it) }
            val dueArray = repo.due()
            due = dueArray.length()
            val ids = HashSet<String>()
            for (i in 0 until dueArray.length()) {
                ids.add(dueArray.getJSONObject(i).getJSONObject("plant").getString("id"))
            }
            dueIds = ids
            val stats = repo.stats()
            fertilizerDue = stats.optInt("fertilizer_due", 0)
            pauseUntil = if (stats.has("care_pause_until") && !stats.isNull("care_pause_until")) {
                stats.optString("care_pause_until").takeIf { it.isNotBlank() } ?: ""
            } else {
                ""
            }
            val sched = repo.plantSchedule()
            val map = HashMap<String, JSONObject>()
            for (i in 0 until sched.length()) {
                val entry = sched.getJSONObject(i)
                map[entry.getString("id")] = entry
            }
            schedule = map
            // Header count matches the buttons that are actually visible.
            fertilizerDue = map.values.count {
                it.optBoolean("fertilizer_due_soon", false)
            }
            // Ask once per session whether the cycle should follow reality.
            if (!trendsFetched) {
                val proposals = repo.trends()
                trendQueue = (0 until proposals.length()).map { proposals.getJSONObject(it) }
                trendsFetched = true
            }
            // Frost check: only year-round outdoor plants can be at risk, so
            // the list is usually empty and nothing pops up.
            val frost = repo.plantWarnings().optJSONArray("warnings")
            warnings = if (frost == null) {
                emptyList()
            } else {
                (0 until frost.length()).map { frost.getJSONObject(it) }
            }
            // Keep the home-screen widget in sync with the freshly loaded data.
            WaterMeWidget.requestUpdate(context)
        } catch (e: Exception) {
            message = context.getString(R.string.error_generic, e.message ?: "")
        }
    }

    // SAF folder sync: pull water-me-sync.json, merge it locally, write the
    // merged bundle back. No OAuth client ID or account setup required.
    // Manual sync shows a spinner and a Snackbar with the outcome. Auto sync
    // runs shortly after local changes (debounced), on app start/resume and
    // after settings changes; it stays quiet when nothing changed and only
    // reports imported changes/conflicts.
    fun postSyncMessage(text: String) {
        message = text
        scope.launch { snackbarHostState.showSnackbar(text) }
    }

    suspend fun performSync(manual: Boolean) {
        if (!folderSync.isConfigured()) {
            if (manual) postSyncMessage(context.getString(R.string.sync_folder_no_folder))
            return
        }
        syncMutex.withLock {
            syncing = true
            try {
                val result = folderSync.sync(repo)
                conflicts = result.conflicts
                val changed = result.plantsAdded + result.plantsUpdated +
                    result.eventsAdded > 0
                val text = if (result.conflicts.isEmpty()) {
                    context.getString(
                        R.string.sync_folder_synced,
                        result.plantsAdded,
                        result.plantsUpdated,
                        result.eventsAdded,
                    )
                } else {
                    context.getString(R.string.sync_conflicts, result.conflicts.size)
                }
                reload()
                if (manual || changed || result.conflicts.isNotEmpty()) {
                    postSyncMessage(text)
                } else {
                    message = text
                }
            } catch (e: Exception) {
                if (manual) {
                    postSyncMessage(context.getString(R.string.sync_error, e.message ?: ""))
                } else {
                    Log.w("WaterMe", "auto sync: ${e.message}")
                }
            } finally {
                syncing = false
            }
        }
    }

    fun syncFolder() {
        if (syncing) return
        if (!folderSync.isConfigured()) {
            postSyncMessage(context.getString(R.string.sync_folder_no_folder))
            return
        }
        scope.launch { performSync(manual = true) }
    }

    /** Coalesce rapid user actions into one background sync shortly after. */
    fun scheduleAutoSync(delayMs: Long = AUTO_SYNC_DELAY_MS) {
        if (!folderSync.isConfigured()) return
        autoSyncPending = true
        if (autoSyncJob?.isActive == true) return
        autoSyncJob = scope.launch {
            while (autoSyncPending) {
                delay(delayMs)
                autoSyncPending = false
                performSync(manual = false)
            }
        }
    }

    // Pull remote changes when the app starts or returns to the foreground.
    LaunchedEffect(Unit) { scheduleAutoSync(delayMs = 500) }
    val lifecycleOwner = LocalLifecycleOwner.current
    DisposableEffect(lifecycleOwner) {
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) {
                scheduleAutoSync(delayMs = 500)
            }
        }
        lifecycleOwner.lifecycle.addObserver(observer)
        onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
    }
    // Settings changes (country, zone, backup import) live in the sibling
    // dialog; MainActivity bumps this epoch so the changed DB is pushed too.
    LaunchedEffect(autoSyncEpoch) {
        if (autoSyncEpoch > 0) scheduleAutoSync(delayMs = 500)
    }

    val pickSyncFolder = rememberLauncherForActivityResult(
        ActivityResultContracts.OpenDocumentTree()
    ) { uri ->
        if (uri != null) {
            folderSync.connect(uri)
            syncFolder()
        }
    }

    // Re-read the list whenever settings (e.g. air conditioning, country)
    // have changed — those immediately rewrite the stored intervals.
    LaunchedEffect(settingsEpoch) { reload() }

    // A new country or USDA zone can flip the frost verdict for existing
    // outdoor plants. Forget earlier "keep it outside" decisions so the
    // warning is shown again instead of leaving the plants silently wrong.
    LaunchedEffect(climateEpoch) {
        if (climateEpoch > 0) warningsAcknowledged = false
    }

    fun isOverdue(plant: JSONObject): Boolean =
        (schedule[plant.optString("id")]?.optInt("days_overdue", 0) ?: 0) > 0

    val rooms = plants
        .map { it.optString("room", "") }
        .filter { it.isNotBlank() }
        .distinct()
        .sorted()

    val displayPlants = plants
        .filter { roomFilter == null || it.optString("room", "") == roomFilter }
        .filter { !dueOnly || it.getString("id") in dueIds }
        .filter { plant ->
            val q = query.trim()
            q.isEmpty() ||
                plant.optString("name").contains(q, ignoreCase = true) ||
                plant.optString("room").contains(q, ignoreCase = true) ||
                plant.optString("species_display").contains(q, ignoreCase = true)
        }
        .let { list ->
            val sorted = when (sortMode) {
                SortMode.Default -> list
                SortMode.Due -> list.sortedBy {
                    schedule[it.optString("id")]?.optString("due_at") ?: ""
                }
                SortMode.IntervalShort -> list.sortedBy {
                    it.optJSONObject("schedule")?.optInt("interval_days", Int.MAX_VALUE)
                        ?: Int.MAX_VALUE
                }
                SortMode.IntervalLong -> list.sortedByDescending {
                    it.optJSONObject("schedule")?.optInt("interval_days", 0) ?: 0
                }
            }
            if (sortReversed) sorted.reversed() else sorted
        }

    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Text(
                        stringResource(R.string.title_due, due, fertilizerDue),
                        maxLines = 2,
                        style = MaterialTheme.typography.titleSmall,
                    )
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.primaryContainer,
                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                ),
                actions = {
                    TextButton(onClick = { pickSyncFolder.launch(null) }) {
                        Text(stringResource(R.string.action_connect))
                    }
                    TextButton(onClick = { syncFolder() }, enabled = !syncing) {
                        if (syncing) {
                            CircularProgressIndicator(
                                modifier = Modifier.size(18.dp),
                                strokeWidth = 2.dp,
                            )
                        } else {
                            Text(stringResource(R.string.action_sync))
                        }
                    }
                    TextButton(onClick = onSettings) { Text("⚙") }
                }
            )
        },
        floatingActionButton = {
            FloatingActionButton(onClick = { showAdd = true }) { Text("+") }
        },
        snackbarHost = { SnackbarHost(snackbarHostState) },
    ) { padding ->
        Column(Modifier.padding(padding)) {
            // --- Minimal toolbar -------------------------------------------
            // Collapsed: magnifier, the current filter and a sort arrow.
            // Tapping one expands only that part.
            val currentFilter = when {
                dueOnly && roomFilter != null -> "$filterDue · $roomFilter"
                dueOnly -> filterDue
                roomFilter != null -> roomFilter!!
                else -> filterAll
            }
            val filterActive = dueOnly || roomFilter != null
            val sortArrow = when (sortMode) {
                SortMode.Default -> if (sortReversed) "↓" else "↕"
                SortMode.IntervalLong -> if (sortReversed) "↑" else "↓"
                else -> if (sortReversed) "↓" else "↑"
            }

            Row(
                Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 4.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                TextButton(onClick = {
                    searchOpen = !searchOpen
                    if (!searchOpen) query = ""
                    filtersOpen = false
                    sortOpen = false
                }) { Text(if (searchOpen) "✕" else "🔍") }
                Spacer(Modifier.weight(1f))
                FilterChip(
                    selected = filterActive,
                    onClick = {
                        filtersOpen = !filtersOpen
                        sortOpen = false
                    },
                    label = {
                        Text(
                            currentFilter,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.widthIn(max = 150.dp),
                        )
                    },
                )
                Spacer(Modifier.width(6.dp))
                FilterChip(
                    selected = sortMode != SortMode.Default,
                    onClick = {
                        sortOpen = !sortOpen
                        filtersOpen = false
                    },
                    label = { Text(sortArrow) },
                )
            }
            if (searchOpen) {
                OutlinedTextField(
                    value = query,
                    onValueChange = { query = it },
                    label = { Text(searchPlants) },
                    singleLine = true,
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 8.dp, vertical = 4.dp)
                        .focusRequester(searchFocus),
                )
            }
            // --- Filter list (only when expanded) ---------------------------
            if (filtersOpen) {
                Row(
                    Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState())
                        .padding(horizontal = 8.dp, vertical = 4.dp),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    FilterChip(
                        selected = !filterActive,
                        onClick = {
                            roomFilter = null
                            dueOnly = false
                        },
                        label = { Text(filterAll) },
                    )
                    FilterChip(
                        selected = dueOnly,
                        onClick = { dueOnly = !dueOnly },
                        label = { Text(filterDue) },
                    )
                    rooms.forEach { room ->
                        FilterChip(
                            selected = roomFilter == room,
                            // Second tap on the active room clears the filter.
                            onClick = {
                                roomFilter = if (roomFilter == room) null else room
                            },
                            label = { Text(room) },
                        )
                    }
                }
            }
            // --- Sort list (only when expanded) -----------------------------
            if (sortOpen) {
                Row(
                    Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState())
                        .padding(horizontal = 8.dp),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    listOf(
                        SortMode.Default to sortDefault,
                        SortMode.Due to sortDue,
                        SortMode.IntervalShort to sortIntervalShort,
                        SortMode.IntervalLong to sortIntervalLong,
                    ).forEach { (mode, label) ->
                        FilterChip(
                            selected = sortMode == mode,
                            onClick = { chooseSort(mode) },
                            label = { Text(label) },
                        )
                    }
                }
            }

            if (pauseUntil.isNotEmpty()) {
                Card(
                    Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 8.dp, vertical = 4.dp),
                    colors = CardDefaults.cardColors(
                        containerColor = MaterialTheme.colorScheme.secondaryContainer,
                    ),
                ) {
                    Row(
                        Modifier.padding(horizontal = 12.dp, vertical = 2.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            context.getString(
                                R.string.list_pause_banner,
                                formatDateValue(context, pauseUntil) ?: pauseUntil,
                            ),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSecondaryContainer,
                            modifier = Modifier.weight(1f),
                        )
                        TextButton(onClick = {
                            scope.launch {
                                try {
                                    repo.configureCarePause(null)
                                    reload()
                                } catch (e: Exception) {
                                    message = context.getString(
                                        R.string.error_generic, e.message ?: ""
                                    )
                                }
                            }
                        }) { Text(stringResource(R.string.action_pause_end)) }
                    }
                }
            }
            if (message.isNotEmpty()) {
                Text(
                    message,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(8.dp),
                )
            }
            if (conflicts.isNotEmpty()) {
                Card(
                    Modifier.padding(8.dp),
                    colors = CardDefaults.cardColors(
                        containerColor = MaterialTheme.colorScheme.errorContainer,
                    ),
                ) {
                    Column(Modifier.padding(12.dp)) {
                        Text(
                            conflictTitle,
                            style = MaterialTheme.typography.titleMedium,
                            color = MaterialTheme.colorScheme.onErrorContainer,
                        )
                        conflicts.forEach { conflict ->
                            Text(
                                context.getString(R.string.conflict_item, conflict),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onErrorContainer,
                            )
                        }
                        TextButton(onClick = { conflicts = emptyList() }) {
                            Text(acknowledge)
                        }
                    }
                }
            }
            LazyColumn {
                items(displayPlants, key = { it.getString("id") }) { plant ->
                    val plantSchedule = plant.optJSONObject("schedule")
                    val overdue = isOverdue(plant)
                    // Same set as the header counter: due today or overdue.
                    val plantDue = plant.getString("id") in dueIds
                    val container = if (overdue) {
                        MaterialTheme.colorScheme.errorContainer
                    } else {
                        MaterialTheme.colorScheme.surface
                    }
                    val content = if (overdue) {
                        MaterialTheme.colorScheme.onErrorContainer
                    } else {
                        MaterialTheme.colorScheme.onSurface
                    }
                    val photo = plant.optString("photo_path", "")
                    val hasPhoto = remember(photo) {
                        photo.isNotBlank() && File(photo).isFile
                    }
                    val textColor = if (hasPhoto) Color.White else content
                    Box(
                        Modifier
                            .fillMaxWidth()
                            .clickable { detailPlant = plant }
                    ) {
                        if (hasPhoto) {
                            // Original look: the plant photo fills the row and
                            // a dark scrim keeps the text readable. Overdue
                            // rows keep their red warning tint.
                            PlantPhoto(
                                photo,
                                Modifier.matchParentSize(),
                                focusX = plant.optDouble("photo_focus_x", 0.5)
                                    .toFloat().coerceIn(0f, 1f),
                                focusY = plant.optDouble("photo_focus_y", 0.5)
                                    .toFloat().coerceIn(0f, 1f),
                            )
                            Box(
                                Modifier
                                    .matchParentSize()
                                    .background(
                                        if (overdue) Color(0xCC551010) else Color(0xCC1F2A24)
                                    )
                            )
                        }
                        ListItem(
                            colors = ListItemDefaults.colors(
                                containerColor = if (hasPhoto) Color.Transparent else container
                            ),
                            headlineContent = {
                                Text(
                                    plant.getString("name"),
                                    style = MaterialTheme.typography.titleMedium,
                                    color = textColor,
                                )
                            },
                            supportingContent = {
                                // Outdoor plants are marked so a glance at the
                                // list shows which cycle follows the weather.
                                val locationTag = when (plant.optString("location", "indoor")) {
                                    "outdoor_seasonal" -> stringResource(R.string.location_seasonal)
                                    "outdoor_year_round" ->
                                        stringResource(R.string.location_year_round)
                                    else -> null
                                }
                                val summary = stringResource(
                                    R.string.schedule_summary,
                                    plantSchedule?.optInt("interval_days", 0) ?: 0,
                                    plantSchedule?.optInt("amount_ml", 0) ?: 0,
                                )
                                Text(
                                    if (locationTag == null) summary else "$locationTag · $summary",
                                    style = MaterialTheme.typography.bodyMedium,
                                    color = if (hasPhoto) {
                                        Color.White.copy(alpha = 0.85f)
                                    } else {
                                        content
                                    },
                                )
                            },
                            trailingContent = {
                                Column {
                                    Row(verticalAlignment = Alignment.CenterVertically) {
                                        Button(
                                            onClick = {
                                                scope.launch {
                                                    try {
                                                        // Use the id: names can be ambiguous
                                                        // (e.g. "Geldbaum" vs "Samt-Geldbaum").
                                                        repo.water(plant.getString("id"))
                                                        reload()
                                                        scheduleAutoSync()
                                                    } catch (e: Exception) {
                                                        message = context.getString(
                                                            R.string.error_generic, e.message ?: ""
                                                        )
                                                    }
                                                }
                                            },
                                            colors = ButtonDefaults.buttonColors(
                                                containerColor = WaterBlue,
                                                contentColor = Color.White,
                                            ),
                                        ) { Text(stringResource(R.string.action_water)) }
                                        // Only due plants can be postponed: the
                                        // soil is still wet, so the cycle simply
                                        // waits a few days instead of restarting.
                                        if (plantDue) {
                                            Spacer(Modifier.width(4.dp))
                                            Button(
                                                onClick = { snoozeTarget = plant },
                                                colors = ButtonDefaults.buttonColors(
                                                    containerColor = SnoozeGrey,
                                                    contentColor = Color.White,
                                                ),
                                                contentPadding = PaddingValues(
                                                    horizontal = 10.dp, vertical = 8.dp
                                                ),
                                                modifier = Modifier.semantics {
                                                    contentDescription = snoozeLabel
                                                },
                                            ) { Text("⏰") }
                                        }
                                    }
                                    // Fertilizing is rare: offer the action only
                                    // within the 3-day window before its due date
                                    // (or when overdue). Early fertilization is
                                    // recorded via the edit dialog instead.
                                    val feedSoon = schedule[plant.optString("id")]
                                        ?.optBoolean("fertilizer_due_soon", false)
                                        ?: false
                                    if (feedSoon) {
                                        Button(
                                            onClick = {
                                                scope.launch {
                                                    try {
                                                        repo.fertilize(plant.getString("id"))
                                                        reload()
                                                        scheduleAutoSync()
                                                    } catch (e: Exception) {
                                                        message = context.getString(
                                                            R.string.error_fertilize, e.message ?: ""
                                                        )
                                                    }
                                                }
                                            },
                                            colors = ButtonDefaults.buttonColors(
                                                containerColor = FertilizeBrown,
                                                contentColor = Color.White,
                                            ),
                                        ) { Text(stringResource(R.string.action_fertilize)) }
                                    }
                                }
                            }
                        )
                    }
                }
            }
        }
    }

    if (showAdd) {
        AddPlantDialog(
            repo = repo,
            country = country,
            month = month,
            rooms = rooms,
            onDismiss = { showAdd = false },
            onSaved = {
                showAdd = false
                scope.launch {
                    reload()
                    scheduleAutoSync()
                }
            },
        )
    }

    detailPlant?.let { plant ->
        PlantDetailDialog(
            plant = plant,
            lastDates = schedule[plant.optString("id")],
            onDismiss = { detailPlant = null },
            onEdit = {
                detailPlant = null
                editPlant = plant
            },
        )
    }

    editPlant?.let { plant ->
        EditPlantDialog(
            plant = plant,
            repo = repo,
            lastDates = schedule[plant.optString("id")],
            rooms = rooms,
            onDismiss = { editPlant = null },
            onSaved = {
                editPlant = null
                scope.launch {
                    reload()
                    scheduleAutoSync()
                }
            },
        )
    }

    snoozeTarget?.let { plant ->
        SnoozeDialog(
            plantName = plant.optString("name"),
            onDismiss = { snoozeTarget = null },
            onPick = { days ->
                snoozeTarget = null
                scope.launch {
                    try {
                        // Use the id: names can be ambiguous.
                        repo.snooze(plant.getString("id"), days)
                        message = context.getString(R.string.snooze_done)
                        reload()
                        scheduleAutoSync()
                    } catch (e: Exception) {
                        message = context.getString(R.string.error_generic, e.message ?: "")
                    }
                }
            },
        )
    }

    // Only ask while no other dialog is open.
    if (!showAdd && detailPlant == null && editPlant == null && snoozeTarget == null) {
        trendQueue.firstOrNull()?.let { proposal ->
            val plantId = proposal.optString("id")
            TrendDialog(
                plantName = proposal.optString("name"),
                direction = proposal.optString("direction", "later"),
                consecutive = proposal.optInt("consecutive", 0),
                averageGapDays = proposal.optInt("average_gap_days", 0),
                currentEffectiveDays = proposal.optInt("current_effective_days", 0),
                newEffectiveDays = proposal.optInt("new_effective_days", 0),
                onApply = {
                    // Drop the head first so the next proposal can show up.
                    trendQueue = trendQueue.drop(1)
                    scope.launch {
                        try {
                            repo.applyTrend(plantId)
                            message = context.getString(R.string.trend_done)
                            reload()
                            scheduleAutoSync()
                        } catch (e: Exception) {
                            message = context.getString(R.string.error_generic, e.message ?: "")
                        }
                    }
                },
                onKeep = {
                    trendQueue = trendQueue.drop(1)
                    scope.launch {
                        try {
                            repo.dismissTrend(plantId)
                            scheduleAutoSync()
                        } catch (e: Exception) {
                            message = context.getString(R.string.error_generic, e.message ?: "")
                        }
                        reload()
                    }
                },
                onDismiss = { trendQueue = emptyList() },
            )
        }
    }

    // Frost warnings for plants that stay outside all year: the species does
    // not survive the typical winter here (or only as an adult). Shown once
    // per session and never blocking — the plant stays exactly as it is.
    if (!showAdd && detailPlant == null && editPlant == null && snoozeTarget == null &&
        warnings.isNotEmpty() && !warningsAcknowledged
    ) {
        AlertDialog(
            onDismissRequest = { warningsAcknowledged = true },
            title = { Text(stringResource(R.string.warning_outdoor_title)) },
            text = {
                Column(
                    Modifier
                        .fillMaxWidth()
                        .heightIn(max = (LocalConfiguration.current.screenHeightDp * 0.5f).dp)
                        .verticalScroll(rememberScrollState())
                ) {
                    warnings.forEach { warning ->
                        val name = warning.optString("name")
                        val kind = warning.optString("kind")
                        val speciesMin = warning.optInt("species_min_temp_c", 0)
                        val juvenileMin = if (warning.isNull("juvenile_min_temp_c")) {
                            speciesMin
                        } else {
                            warning.optInt("juvenile_min_temp_c", speciesMin)
                        }
                        val countryMin = if (warning.isNull("country_min_temp_c")) {
                            null
                        } else {
                            warning.optInt("country_min_temp_c")
                        }
                        val line = when (kind) {
                            "juvenile_risk" -> context.getString(
                                R.string.warning_juvenile_risk, name, juvenileMin, countryMin ?: 0
                            )
                            "zone_missing" -> context.getString(
                                R.string.warning_zone_missing, name, speciesMin
                            )
                            else -> context.getString(
                                R.string.warning_frost_risk, name, speciesMin, countryMin ?: 0
                            )
                        }
                        Text(
                            "• $line",
                            style = MaterialTheme.typography.bodyMedium,
                            modifier = Modifier.padding(vertical = 4.dp),
                        )
                    }
                    Text(
                        stringResource(R.string.warning_outdoor_note),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(top = 8.dp),
                    )
                }
            },
            confirmButton = {
                TextButton(onClick = { warningsAcknowledged = true }) {
                    Text(stringResource(R.string.warning_outdoor_keep))
                }
            },
        )
    }
}
