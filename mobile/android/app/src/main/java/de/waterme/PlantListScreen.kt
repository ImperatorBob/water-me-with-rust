package de.waterme

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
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
import java.text.DateFormat
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.util.Date
import android.util.Log

private const val AUTO_SYNC_DELAY_MS = 2_000L

private enum class SortMode { Default, Due, IntervalShort, IntervalLong }
private enum class ScreenMode { List, Calendar }
private enum class CareKind { Water, SpecialCare }

private data class CareTask(
    val plant: JSONObject,
    val kind: CareKind,
    val dueAt: Instant,
    val dueDate: LocalDate,
    val taskId: String = "",
    val taskName: String = "",
)

private data class AgendaGroup(
    val key: String,
    val title: String,
    val tasks: List<CareTask>,
)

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
    openPlantId: String? = null,
    onOpenPlantHandled: () -> Unit = {},
) {
    val context = LocalContext.current
    var plants by remember { mutableStateOf<List<JSONObject>>(emptyList()) }
    var schedule by remember { mutableStateOf<Map<String, JSONObject>>(emptyMap()) }
    var due by remember { mutableStateOf(0) }
    var dueIds by remember { mutableStateOf<Set<String>>(emptySet()) }
    var specialCareCount by remember { mutableStateOf(0) }
    var specialCareDue by remember { mutableStateOf<List<JSONObject>>(emptyList()) }
    var diaryEnabled by remember { mutableStateOf(false) }
    var extraFieldsEnabled by remember { mutableStateOf(false) }
    var loadedOnce by remember { mutableStateOf(false) }
    var diaryPlant by remember { mutableStateOf<JSONObject?>(null) }
    var lightMeterPlant by remember { mutableStateOf<JSONObject?>(null) }
    var specialCarePlantId by remember { mutableStateOf<String?>(null) }
    var specialCareBusy by remember { mutableStateOf(false) }
    var pauseUntil by remember { mutableStateOf("") }
    var message by remember { mutableStateOf("") }
    var syncing by remember { mutableStateOf(false) }
    var conflicts by remember { mutableStateOf<List<String>>(emptyList()) }
    var showAdd by remember { mutableStateOf(false) }
    var detailPlant by remember { mutableStateOf<JSONObject?>(null) }
    var guideOpen by remember { mutableStateOf(false) }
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
    var mode by remember { mutableStateOf(ScreenMode.List) }
    var agendaDays by remember { mutableStateOf(7) }
    var taskFilter by remember { mutableStateOf<CareKind?>(null) }
    var selectionMode by remember { mutableStateOf(false) }
    var selectedIds by remember { mutableStateOf<Set<String>>(emptySet()) }
    var batchBusy by remember { mutableStateOf(false) }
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
    val specialCareLabel = stringResource(R.string.action_special_care)
    val sortDefault = stringResource(R.string.sort_default)
    val sortDue = stringResource(R.string.sort_due)
    val sortIntervalShort = stringResource(R.string.sort_interval_short)
    val sortIntervalLong = stringResource(R.string.sort_interval_long)
    val viewCalendarLabel = stringResource(R.string.view_calendar)
    val viewListLabel = stringResource(R.string.view_list)
    val selectionModeLabel = stringResource(R.string.selection_mode)
    val diaryLabel = stringResource(R.string.diary_action)

    suspend fun reload() {
        try {
            val array = repo.plants()
            val loadedPlants = (0 until array.length()).map { array.getJSONObject(it) }
            plants = loadedPlants
            // Drop selections of plants that disappeared (e.g. after a sync).
            selectedIds = selectedIds.intersect(loadedPlants.map { it.optString("id") }.toSet())
            val dueArray = repo.due()
            due = dueArray.length()
            val ids = HashSet<String>()
            for (i in 0 until dueArray.length()) {
                ids.add(dueArray.getJSONObject(i).getJSONObject("plant").getString("id"))
            }
            dueIds = ids
            val stats = repo.stats()
            diaryEnabled = stats.optBoolean("diary_enabled", false)
            extraFieldsEnabled = stats.optBoolean("extra_fields_enabled", false)
            pauseUntil = if (stats.has("care_pause_until") && !stats.isNull("care_pause_until")) {
                stats.optString("care_pause_until").takeIf { it.isNotBlank() } ?: ""
            } else {
                ""
            }
            val specialArray = repo.specialCareDue()
            val specialList = (0 until specialArray.length()).mapNotNull {
                specialArray.optJSONObject(it)
            }
            specialCareDue = specialList
            specialCareCount = specialList.size
            val sched = repo.plantSchedule()
            val map = HashMap<String, JSONObject>()
            for (i in 0 until sched.length()) {
                val entry = sched.getJSONObject(i)
                map[entry.getString("id")] = entry
            }
            schedule = map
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
            loadedOnce = true
            // Watered here or on another device: drop its reminder as well.
            runCatching { DueNotifications.update(context, repo) }.onFailure {
                Log.w("WaterMe", "notification update: ${it.message}")
            }
        } catch (e: Exception) {
            message = context.getString(R.string.error_generic, e.message ?: "")
        }
    }

    // SAF folder sync: pull every snapshot (water-me-sync*.json), merge them
    // locally, write our own snapshot back. No OAuth client ID or account
    // setup required.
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
                val photoErrorSuffix = if (result.photoErrors.isNotEmpty()) {
                    " " + context.getString(
                        R.string.sync_folder_photo_errors,
                        result.photoErrors.joinToString("; "),
                    )
                } else {
                    ""
                }
                val text = if (result.conflicts.isEmpty()) {
                    val photosSuffix = if (
                        result.photosUploaded + result.photosDownloaded > 0
                    ) {
                        " " + context.getString(
                            R.string.sync_folder_photos,
                            result.photosUploaded,
                            result.photosDownloaded,
                        )
                    } else {
                        ""
                    }
                    context.getString(
                        R.string.sync_folder_synced,
                        result.plantsAdded,
                        result.plantsUpdated,
                        result.eventsAdded,
                    ) + photosSuffix + photoErrorSuffix
                } else {
                    context.getString(R.string.sync_conflicts, result.conflicts.size) +
                        photoErrorSuffix
                }
                reload()
                if (
                    manual || changed || result.conflicts.isNotEmpty() ||
                    result.photoErrors.isNotEmpty()
                ) {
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
                EventLog.append(context, "sync", "failed: ${e.message ?: e.javaClass.simpleName}")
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

    fun toggleSelection(id: String) {
        selectedIds = if (id in selectedIds) selectedIds - id else selectedIds + id
    }

    /**
     * Mark all selected plants as watered or fertilized in one go. Each plant
     * gets its own append-only event (via the Rust FFI); afterwards the derived
     * schedules are refreshed, the widget updated and the debounced auto sync
     * triggered once for the whole batch.
     */
    fun runBatch(kind: CareKind) {
        if (batchBusy || selectedIds.isEmpty()) return
        val ids = selectedIds.toList()
        batchBusy = true
        scope.launch {
            try {
                var done = 0
                val dueSpecial = if (kind == CareKind.SpecialCare) {
                    val array = repo.specialCareDue()
                    (0 until array.length()).mapNotNull { array.optJSONObject(it) }
                } else {
                    emptyList()
                }
                for (id in ids) {
                    if (kind == CareKind.Water) {
                        repo.water(id)
                        done++
                    } else {
                        val tasksForPlant = dueSpecial.filter {
                            it.optString("plant_id") == id
                        }
                        if (tasksForPlant.isNotEmpty()) done++
                        for (task in tasksForPlant) {
                            repo.specialCareComplete(id, task.optString("task_id"))
                        }
                    }
                }
                repo.refreshSchedules()
                message = context.getString(
                    if (kind == CareKind.Water) R.string.batch_water_done
                    else R.string.batch_special_care_done,
                    done,
                )
                selectionMode = false
                selectedIds = emptySet()
                reload()
                scheduleAutoSync()
            } catch (e: Exception) {
                message = context.getString(R.string.error_generic, e.message ?: "")
                reload()
            } finally {
                batchBusy = false
            }
        }
    }

    fun markTaskDone(task: CareTask) {
        if (batchBusy) return
        val id = task.plant.optString("id")
        batchBusy = true
        scope.launch {
            try {
                if (task.kind == CareKind.Water) {
                    repo.water(id)
                } else {
                    repo.specialCareComplete(id, task.taskId)
                }
                repo.refreshSchedules()
                reload()
                scheduleAutoSync()
            } catch (e: Exception) {
                message = context.getString(R.string.error_generic, e.message ?: "")
            } finally {
                batchBusy = false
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
            // Leaving right after watering: hand the pending sync to a worker,
            // otherwise the other device keeps reminding until the next sync.
            if (event == Lifecycle.Event.ON_STOP && (autoSyncPending || syncing)) {
                SyncWorker.enqueueNow(context.applicationContext)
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

    // Deep link from a scanned QR label: open the plant detail dialog once
    // the list is loaded, or report when the plant no longer exists.
    LaunchedEffect(openPlantId, loadedOnce, plants) {
        val id = openPlantId ?: return@LaunchedEffect
        if (!loadedOnce) return@LaunchedEffect
        val match = plants.firstOrNull { it.optString("id") == id }
        if (match != null) {
            detailPlant = match
        } else {
            message = context.getString(R.string.deep_link_plant_missing)
        }
        onOpenPlantHandled()
    }

    val rooms = plants
        .map { it.optString("room", "") }
        .filter { it.isNotBlank() }
        .distinct()
        .sorted()

    val filteredPlants = plants
        .filter { roomFilter == null || it.optString("room", "") == roomFilter }
        .filter { plant ->
            val q = query.trim()
            q.isEmpty() ||
                plant.optString("name").contains(q, ignoreCase = true) ||
                plant.optString("room").contains(q, ignoreCase = true) ||
                plant.optString("species_display").contains(q, ignoreCase = true)
        }

    val displayPlants = filteredPlants
        .filter { !dueOnly || it.getString("id") in dueIds }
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
    val selectableIds = if (mode == ScreenMode.List) {
        displayPlants.map { it.optString("id") }.toSet()
    } else {
        filteredPlants.map { it.optString("id") }.toSet()
    }

    // --- Agenda / calendar tasks (all dates come from the Rust schedule) ----
    val todayDate = LocalDate.now()
    val locale = context.resources.configuration.locales[0]
    val agendaTasks = ArrayList<CareTask>()
    for (plant in filteredPlants) {
        val id = plant.optString("id")
        val plantSchedule = schedule[id] ?: continue
        if (taskFilter == null || taskFilter == CareKind.Water) {
            parseInstantValue(plantSchedule.optString("due_at"))?.let { instant ->
                agendaTasks.add(
                    CareTask(
                        plant, CareKind.Water, instant,
                        instant.atZone(ZoneId.systemDefault()).toLocalDate(),
                    )
                )
            }
        }
        if (taskFilter == null || taskFilter == CareKind.SpecialCare) {
            val careTasks = plantSchedule.optJSONArray("special_care_tasks")
            if (careTasks != null) {
                for (index in 0 until careTasks.length()) {
                    val task = careTasks.optJSONObject(index) ?: continue
                    parseInstantValue(task.optString("next_due_at"))?.let { instant ->
                        agendaTasks.add(
                            CareTask(
                                plant,
                                CareKind.SpecialCare,
                                instant,
                                instant.atZone(ZoneId.systemDefault()).toLocalDate(),
                                taskId = task.optString("task_id"),
                                taskName = task.optString("name"),
                            )
                        )
                    }
                }
            }
        }
    }
    val rangeEnd = todayDate.plusDays((agendaDays - 1).toLong())
    val agendaGroups: List<AgendaGroup> = buildList {
        val overdue = agendaTasks
            .filter { it.dueDate < todayDate }
            .sortedWith(
                compareBy({ it.dueAt }, { it.plant.optString("name").lowercase(locale) })
            )
        if (overdue.isNotEmpty()) {
            add(AgendaGroup("overdue", context.getString(R.string.calendar_overdue), overdue))
        }
        agendaTasks
            .filter { it.dueDate >= todayDate && it.dueDate <= rangeEnd }
            .groupBy { it.dueDate }
            .toSortedMap()
            .forEach { (date, tasks) ->
                val dateText = DateFormat.getDateInstance(DateFormat.FULL, locale)
                    .format(Date.from(date.atStartOfDay(ZoneId.systemDefault()).toInstant()))
                val title = if (date == todayDate) {
                    "${context.getString(R.string.calendar_today)} · $dateText"
                } else {
                    dateText
                }
                add(
                    AgendaGroup(
                        date.toString(),
                        title,
                        tasks.sortedWith(
                            compareBy(
                                { it.dueAt },
                                { it.plant.optString("name").lowercase(locale) },
                            )
                        ),
                    )
                )
            }
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Text(
                        stringResource(R.string.title_due, due, specialCareCount),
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
                TextButton(
                    onClick = {
                        mode = if (mode == ScreenMode.List) ScreenMode.Calendar else ScreenMode.List
                        filtersOpen = false
                        sortOpen = false
                        searchOpen = false
                        query = ""
                        dueOnly = false
                    },
                    modifier = Modifier.semantics {
                        contentDescription = if (mode == ScreenMode.List) viewCalendarLabel
                        else viewListLabel
                    },
                ) { Text(if (mode == ScreenMode.List) "📅" else "☰") }
                TextButton(
                    onClick = {
                        selectionMode = !selectionMode
                        if (!selectionMode) selectedIds = emptySet()
                        filtersOpen = false
                        sortOpen = false
                    },
                    modifier = Modifier.semantics { contentDescription = selectionModeLabel },
                ) { Text(if (selectionMode) "☑" else "☐") }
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
                if (mode == ScreenMode.List) {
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
            }
            // --- Multi-select actions (batch water / fertilize) ------------
            if (selectionMode) {
                Card(
                    Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 8.dp, vertical = 4.dp),
                    colors = CardDefaults.cardColors(
                        containerColor = MaterialTheme.colorScheme.secondaryContainer,
                    ),
                ) {
                    Column(Modifier.padding(8.dp)) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Text(
                                stringResource(R.string.selection_count, selectedIds.size),
                                style = MaterialTheme.typography.titleSmall,
                                color = MaterialTheme.colorScheme.onSecondaryContainer,
                                modifier = Modifier.weight(1f),
                            )
                            TextButton(
                                onClick = { selectedIds = selectableIds },
                                enabled = !batchBusy && selectableIds.isNotEmpty(),
                            ) { Text(stringResource(R.string.action_select_all)) }
                            TextButton(
                                onClick = {
                                    selectionMode = false
                                    selectedIds = emptySet()
                                },
                                enabled = !batchBusy,
                            ) { Text(stringResource(R.string.action_cancel)) }
                        }
                        Row(
                            Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            Button(
                                onClick = { runBatch(CareKind.Water) },
                                enabled = !batchBusy && selectedIds.isNotEmpty(),
                                colors = ButtonDefaults.buttonColors(
                                    containerColor = WaterBlue,
                                    contentColor = Color.White,
                                ),
                                modifier = Modifier.weight(1f),
                            ) { Text(stringResource(R.string.action_water)) }
                            Button(
                                onClick = { runBatch(CareKind.SpecialCare) },
                                enabled = !batchBusy && selectedIds.isNotEmpty(),
                                colors = ButtonDefaults.buttonColors(
                                    containerColor = FertilizeBrown,
                                    contentColor = Color.White,
                                ),
                                modifier = Modifier.weight(1f),
                            ) { Text(stringResource(R.string.action_special_care)) }
                        }
                    }
                }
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
                        selected = !filterActive && taskFilter == null,
                        onClick = {
                            roomFilter = null
                            dueOnly = false
                            taskFilter = null
                        },
                        label = { Text(filterAll) },
                    )
                    if (mode == ScreenMode.List) {
                        FilterChip(
                            selected = dueOnly,
                            onClick = { dueOnly = !dueOnly },
                            label = { Text(filterDue) },
                        )
                    }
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
            if (sortOpen && mode == ScreenMode.List) {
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
            if (mode == ScreenMode.Calendar) {
                Row(
                    Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState())
                        .padding(horizontal = 8.dp, vertical = 4.dp),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    FilterChip(
                        selected = agendaDays == 7,
                        onClick = { agendaDays = 7 },
                        label = { Text(stringResource(R.string.calendar_week)) },
                    )
                    FilterChip(
                        selected = agendaDays == 30,
                        onClick = { agendaDays = 30 },
                        label = { Text(stringResource(R.string.calendar_month)) },
                    )
                    Spacer(Modifier.width(6.dp))
                    FilterChip(
                        selected = taskFilter == null,
                        onClick = { taskFilter = null },
                        label = { Text(filterAll) },
                    )
                    FilterChip(
                        selected = taskFilter == CareKind.Water,
                        onClick = {
                            taskFilter =
                                if (taskFilter == CareKind.Water) null else CareKind.Water
                        },
                        label = { Text(stringResource(R.string.action_water)) },
                    )
                    FilterChip(
                        selected = taskFilter == CareKind.SpecialCare,
                        onClick = {
                            taskFilter =
                                if (taskFilter == CareKind.SpecialCare) null
                                else CareKind.SpecialCare
                        },
                        label = { Text(stringResource(R.string.action_special_care)) },
                    )
                }
                if (agendaGroups.isEmpty()) {
                    Text(
                        stringResource(R.string.calendar_empty),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(16.dp),
                    )
                } else {
                    LazyColumn {
                        agendaGroups.forEach { group ->
                            item(key = "header-${group.key}") {
                                Text(
                                    group.title,
                                    style = MaterialTheme.typography.titleSmall,
                                    color = MaterialTheme.colorScheme.primary,
                                    modifier = Modifier.padding(
                                        horizontal = 12.dp,
                                        vertical = 8.dp,
                                    ),
                                )
                            }
                            items(
                                group.tasks,
                                key = {
                                    "${group.key}-${it.plant.optString("id")}-${it.kind}-" +
                                        it.taskId
                                },
                            ) { task ->
                                val plant = task.plant
                                val id = plant.optString("id")
                                val selected = id in selectedIds
                                val taskLabel = if (task.kind == CareKind.Water) {
                                    stringResource(R.string.action_water)
                                } else {
                                    task.taskName
                                }
                                val detail = buildString {
                                    append(taskLabel)
                                    val room = plant.optString("room", "").trim()
                                    if (room.isNotEmpty()) append(" · ").append(room)
                                    if (task.dueDate < todayDate) {
                                        val dueText = formatDateValue(
                                            context,
                                            task.dueAt.toString(),
                                        )
                                        if (!dueText.isNullOrBlank()) {
                                            append(" · ").append(dueText)
                                        }
                                    }
                                }
                                ListItem(
                                    modifier = Modifier.clickable {
                                        if (selectionMode) {
                                            toggleSelection(id)
                                        } else {
                                            detailPlant = plant
                                        }
                                    },
                                    leadingContent = if (selectionMode) {
                                        {
                                            Text(
                                                if (selected) "☑" else "☐",
                                                style = MaterialTheme.typography.titleLarge,
                                                color = if (task.kind == CareKind.Water) {
                                                    WaterBlue
                                                } else {
                                                    FertilizeBrown
                                                },
                                            )
                                        }
                                    } else null,
                                    headlineContent = { Text(plant.optString("name")) },
                                    supportingContent = { Text(detail) },
                                    trailingContent = if (!selectionMode) {
                                        {
                                            TextButton(
                                                onClick = { markTaskDone(task) },
                                                enabled = !batchBusy,
                                                modifier = Modifier.semantics {
                                                    contentDescription = taskLabel
                                                },
                                            ) { Text("✓") }
                                        }
                                    } else null,
                                )
                            }
                        }
                    }
                }
            } else {
            BoxWithConstraints(Modifier.fillMaxWidth().weight(1f)) {
                val wideLayout = maxWidth >= 600.dp
                if (wideLayout) {
                    LazyVerticalGrid(
                        columns = GridCells.Adaptive(minSize = 260.dp),
                        modifier = Modifier.fillMaxSize(),
                        contentPadding = PaddingValues(8.dp),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        items(
                            count = displayPlants.size,
                            key = { index -> displayPlants[index].getString("id") },
                        ) { index ->
                            val plant = displayPlants[index]
                            val plantId = plant.getString("id")
                            val overdue = isOverdue(plant)
                            val plantDue = plantId in dueIds
                            val scCount = schedule[plantId]
                                ?.optInt("special_care_due_count", 0) ?: 0
                            PlantTile(
                                plant = plant,
                                scheduleEntry = schedule[plantId]
                                    ?: plant.optJSONObject("schedule"),
                                overdue = overdue,
                                plantDue = plantDue,
                                specialCareCount = scCount,
                                selectionMode = selectionMode,
                                selected = plantId in selectedIds,
                                diaryEnabled = diaryEnabled,
                                onOpen = { detailPlant = plant },
                                onToggleSelection = { toggleSelection(plantId) },
                                onWater = {
                                    scope.launch {
                                        try {
                                            repo.water(plantId)
                                            reload()
                                            scheduleAutoSync()
                                        } catch (e: Exception) {
                                            message = context.getString(
                                                R.string.error_generic, e.message ?: ""
                                            )
                                        }
                                    }
                                },
                                onSnooze = { snoozeTarget = plant },
                                onSpecialCare = { specialCarePlantId = plantId },
                                onOpenDiary = { diaryPlant = plant },
                            )
                        }
                    }
                } else {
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
                            .clickable {
                                if (selectionMode) {
                                    toggleSelection(plant.getString("id"))
                                } else {
                                    detailPlant = plant
                                }
                            }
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
                            leadingContent = if (selectionMode) {
                                {
                                    Text(
                                        if (plant.getString("id") in selectedIds) "☑" else "☐",
                                        style = MaterialTheme.typography.titleLarge,
                                        color = textColor,
                                    )
                                }
                            } else null,
                            headlineContent = {
                                Row(verticalAlignment = Alignment.CenterVertically) {
                                    Text(
                                        plant.getString("name"),
                                        style = MaterialTheme.typography.titleMedium,
                                        color = textColor,
                                        modifier = Modifier.weight(1f, fill = false),
                                    )
                                    if (diaryEnabled && !selectionMode) {
                                        Spacer(Modifier.width(4.dp))
                                        Text(
                                            "📔",
                                            style = MaterialTheme.typography.titleMedium,
                                            modifier = Modifier
                                                .clickable { diaryPlant = plant }
                                                .semantics { contentDescription = diaryLabel }
                                                .padding(2.dp),
                                        )
                                    }
                                }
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
                                if (!selectionMode) Column {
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
                                    // Special Care bundles fertilizing and the
                                    // extra care tasks. The button appears only
                                    // when at least one task is due (in
                                    // watering-only mode the Rust schedule
                                    // never reports any).
                                    val plantId = plant.optString("id")
                                    val scCount = schedule[plantId]
                                        ?.optInt("special_care_due_count", 0) ?: 0
                                    if (scCount > 0) {
                                        Spacer(Modifier.height(4.dp))
                                        Button(
                                            onClick = { specialCarePlantId = plantId },
                                            colors = ButtonDefaults.buttonColors(
                                                containerColor = FertilizeBrown,
                                                contentColor = Color.White,
                                            ),
                                            contentPadding = PaddingValues(
                                                horizontal = 10.dp, vertical = 6.dp
                                            ),
                                        ) {
                                            Text(specialCareLabel)
                                            Spacer(Modifier.width(6.dp))
                                            Box(
                                                Modifier
                                                    .size(20.dp)
                                                    .background(Color.White, CircleShape),
                                                contentAlignment = Alignment.Center,
                                            ) {
                                                Text(
                                                    scCount.toString(),
                                                    color = FertilizeBrown,
                                                    style = MaterialTheme.typography.labelSmall,
                                                )
                                            }
                                        }
                                    }
                                }
                            }
                        )
                    }
                }
            }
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
            extraFieldsEnabled = extraFieldsEnabled,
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
            diaryEnabled = diaryEnabled,
            extraFieldsEnabled = extraFieldsEnabled,
            onDismiss = { detailPlant = null },
            onEdit = {
                detailPlant = null
                editPlant = plant
            },
            onOpenGuide = { guideOpen = true },
            onOpenDiary = {
                detailPlant = null
                diaryPlant = plant
            },
            onOpenLightMeter = {
                detailPlant = null
                lightMeterPlant = plant
            },
        )
    }

    lightMeterPlant?.let { plant ->
        LightMeterDialog(
            requiredLight = plant.optString("light", "indirect"),
            displayName = plant.optString("name"),
            onApply = { measured ->
                scope.launch {
                    try {
                        repo.configurePlantLight(plant.optString("id"), measured)
                        reload()
                        scheduleAutoSync()
                    } catch (e: Exception) {
                        message = context.getString(R.string.error_generic, e.message ?: "")
                    }
                }
            },
            onDismiss = { lightMeterPlant = null },
        )
    }

    diaryPlant?.let { plant ->
        PlantDiaryDialog(
            repo = repo,
            needle = plant.optString("id"),
            onDismiss = { diaryPlant = null },
            onChanged = {
                scope.launch {
                    reload()
                    scheduleAutoSync()
                }
            },
        )
    }

    if (guideOpen) {
        SymptomGuideDialog(
            repo = repo,
            onDismiss = { guideOpen = false },
        )
    }

    editPlant?.let { plant ->
        EditPlantDialog(
            plant = plant,
            repo = repo,
            lastDates = schedule[plant.optString("id")],
            rooms = rooms,
            extraFieldsEnabled = extraFieldsEnabled,
            onDismiss = { editPlant = null },
            onSaved = {
                editPlant = null
                scope.launch {
                    reload()
                    scheduleAutoSync()
                }
            },
            onDataChanged = {
                scope.launch {
                    reload()
                    scheduleAutoSync()
                }
            },
        )
    }

    // Close the task dialog once the plant has no due special-care task left;
    // after "Erledigt" the next due task automatically becomes the first one.
    LaunchedEffect(specialCareDue, specialCarePlantId) {
        val id = specialCarePlantId ?: return@LaunchedEffect
        if (specialCareDue.none { it.optString("plant_id") == id }) {
            specialCarePlantId = null
        }
    }

    specialCarePlantId?.let { id ->
        val dueForPlant = specialCareDue.filter { it.optString("plant_id") == id }
        if (dueForPlant.isNotEmpty()) {
            val plantName = plants.firstOrNull { it.optString("id") == id }
                ?.optString("name")
                ?.takeIf { it.isNotBlank() }
                ?: dueForPlant.first().optString("plant_name")
            SpecialCareDialog(
                plantName = plantName,
                tasks = dueForPlant,
                busy = specialCareBusy,
                onDone = { task ->
                    if (!specialCareBusy) {
                        specialCareBusy = true
                        scope.launch {
                            try {
                                repo.specialCareComplete(id, task.optString("task_id"))
                                repo.refreshSchedules()
                                reload()
                                scheduleAutoSync()
                            } catch (e: Exception) {
                                message = context.getString(
                                    R.string.error_generic, e.message ?: ""
                                )
                            } finally {
                                specialCareBusy = false
                            }
                        }
                    }
                },
                onSnooze = { task, days ->
                    if (!specialCareBusy) {
                        specialCareBusy = true
                        scope.launch {
                            try {
                                repo.specialCareSnooze(
                                    id, task.optString("task_id"), days
                                )
                                message = context.getString(R.string.snooze_done)
                                specialCarePlantId = null
                                reload()
                                scheduleAutoSync()
                            } catch (e: Exception) {
                                message = context.getString(
                                    R.string.error_generic, e.message ?: ""
                                )
                            } finally {
                                specialCareBusy = false
                            }
                        }
                    }
                },
                onDismiss = { specialCarePlantId = null },
            )
        }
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
    if (!showAdd && detailPlant == null && editPlant == null && snoozeTarget == null &&
        specialCarePlantId == null && diaryPlant == null && lightMeterPlant == null
    ) {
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
        specialCarePlantId == null && diaryPlant == null && lightMeterPlant == null &&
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
