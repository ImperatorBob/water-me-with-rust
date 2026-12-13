package de.waterme

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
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
import kotlinx.coroutines.launch
import org.json.JSONObject

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PlantListScreen(
    repo: WaterMeRepository,
    country: String,
    month: Int,
    onConnect: () -> Unit,
    onSettings: () -> Unit,
) {
    val context = LocalContext.current
    var plants by remember { mutableStateOf<List<JSONObject>>(emptyList()) }
    var due by remember { mutableStateOf(0) }
    var fertilizerDue by remember { mutableStateOf(0) }
    var message by remember { mutableStateOf("") }
    var conflicts by remember { mutableStateOf<List<String>>(emptyList()) }
    var showAdd by remember { mutableStateOf(false) }
    var selectedPlant by remember { mutableStateOf<JSONObject?>(null) }
    val scope = rememberCoroutineScope()

    // Captured once so they can be used inside coroutine callbacks.
    val syncOk = stringResource(R.string.sync_ok)
    val conflictTitle = stringResource(R.string.conflict_title)
    val acknowledge = stringResource(R.string.action_acknowledge)

    suspend fun reload() {
        try {
            val array = repo.plants()
            plants = (0 until array.length()).map { array.getJSONObject(it) }
            due = repo.due().length()
            fertilizerDue = repo.stats().optInt("fertilizer_due", 0)
        } catch (e: Exception) {
            message = context.getString(R.string.error_generic, e.message ?: "")
        }
    }

    LaunchedEffect(Unit) { reload() }

    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Text(
                        stringResource(R.string.title_due, due, fertilizerDue),
                        maxLines = 2,
                        style = MaterialTheme.typography.titleMedium,
                    )
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.primaryContainer,
                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                ),
                actions = {
                    TextButton(onClick = onConnect) {
                        Text(stringResource(R.string.action_connect))
                    }
                    TextButton(onClick = {
                        scope.launch {
                            try {
                                val report = repo.sync("local", null)
                                val array = report
                                    .optJSONObject("merge")
                                    ?.optJSONArray("conflicts")
                                conflicts = array?.let { items ->
                                    (0 until items.length()).map { index ->
                                        val item = items.getJSONObject(index)
                                        "${item.optString("entity")} ${item.optString("id")}: " +
                                            item.optString("detail")
                                    }
                                } ?: emptyList()
                                message = if (conflicts.isEmpty()) {
                                    syncOk
                                } else {
                                    context.getString(R.string.sync_conflicts, conflicts.size)
                                }
                                reload()
                            } catch (e: Exception) {
                                message = context.getString(R.string.sync_error, e.message ?: "")
                            }
                        }
                    }) { Text(stringResource(R.string.action_sync)) }
                    TextButton(onClick = onSettings) { Text("⚙") }
                }
            )
        },
        floatingActionButton = {
            FloatingActionButton(onClick = { showAdd = true }) {
                Text("+")
            }
        },
    ) { padding ->
        Column(Modifier.padding(padding)) {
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
                items(plants, key = { it.getString("id") }) { plant ->
                    val schedule = plant.getJSONObject("schedule")
                    ListItem(
                        modifier = Modifier.clickable { selectedPlant = plant },
                        colors = ListItemDefaults.colors(
                            containerColor = MaterialTheme.colorScheme.surface,
                        ),
                        headlineContent = {
                            Text(
                                plant.getString("name"),
                                style = MaterialTheme.typography.titleMedium,
                            )
                        },
                        supportingContent = {
                            Text(
                                stringResource(
                                    R.string.schedule_summary,
                                    schedule.getInt("interval_days"),
                                    schedule.getInt("amount_ml"),
                                ),
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        },
                        trailingContent = {
                            Column {
                                Button(onClick = {
                                    scope.launch {
                                        try {
                                            repo.water(plant.getString("name"))
                                            reload()
                                        } catch (e: Exception) {
                                            message = context.getString(
                                                R.string.error_generic, e.message ?: ""
                                            )
                                        }
                                    }
                                }) { Text(stringResource(R.string.action_water)) }
                                TextButton(onClick = {
                                    scope.launch {
                                        try {
                                            repo.fertilize(plant.getString("name"))
                                            reload()
                                        } catch (e: Exception) {
                                            message = context.getString(
                                                R.string.error_fertilize, e.message ?: ""
                                            )
                                        }
                                    }
                                }) { Text(stringResource(R.string.action_fertilize)) }
                            }
                        }
                    )
                }
            }
        }
    }

    if (showAdd) {
        AddPlantDialog(
            repo = repo,
            country = country,
            month = month,
            onDismiss = { showAdd = false },
            onSaved = {
                showAdd = false
                scope.launch { reload() }
            },
        )
    }

    selectedPlant?.let { plant ->
        EditPlantDialog(
            plant = plant,
            repo = repo,
            onDismiss = { selectedPlant = null },
            onSaved = {
                selectedPlant = null
                scope.launch { reload() }
            },
        )
    }
}
