package de.waterme

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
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
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject

private fun JSONArray.toObjects(): List<JSONObject> =
    (0 until length()).mapNotNull { optJSONObject(it) }

/**
 * Manage the special-care tasks of one plant: enable/disable, change the
 * interval, remove extra tasks and add built-in or custom tasks. The
 * fertilizing cycle is shown for reference and edited via the fertilizer
 * interval in [EditPlantDialog]. All due dates and history results come from
 * Rust; the dialog never calculates schedules itself.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SpecialCareTasksDialog(
    repo: WaterMeRepository,
    needle: String,
    plantName: String,
    onDismiss: () -> Unit,
    onChanged: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var tasks by remember { mutableStateOf<List<JSONObject>>(emptyList()) }
    var kinds by remember { mutableStateOf<List<JSONObject>>(emptyList()) }
    // null = list; NEW_TASK = add form; otherwise the task id being edited.
    var formKey by remember { mutableStateOf<String?>(null) }
    var editKind by remember { mutableStateOf("leaf_cleaning") }
    var editName by remember { mutableStateOf("") }
    var editInterval by remember { mutableStateOf("14") }
    var editInstructions by remember { mutableStateOf("") }
    var editEnabled by remember { mutableStateOf(true) }
    var busy by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf("") }

    suspend fun loadTasks() {
        val result = repo.specialCareTasks(needle)
        tasks = result.optJSONArray("tasks")?.toObjects() ?: emptyList()
    }

    LaunchedEffect(needle) {
        try {
            kinds = repo.specialCareKinds().toObjects()
            if (kinds.isNotEmpty()) editKind = kinds.first().optString("kind")
            loadTasks()
        } catch (e: Exception) {
            error = context.getString(R.string.error_generic, e.message ?: "")
        }
    }

    fun openNew() {
        error = ""
        formKey = NEW_TASK
        val first = kinds.firstOrNull()
        editKind = first?.optString("kind") ?: "leaf_cleaning"
        editName = ""
        editInterval = (first?.optInt("default_interval_days", 14) ?: 14).toString()
        editInstructions = ""
        editEnabled = true
    }

    fun openEdit(task: JSONObject) {
        error = ""
        formKey = task.optString("task_id")
        editKind = task.optString("kind")
        editName = task.optString("stored_name", task.optString("custom_name"))
        editInterval = task.optInt("interval_days", 14).toString()
        editInstructions = task.optString("stored_instructions")
        editEnabled = task.optBoolean("enabled", true)
    }

    fun saveForm() {
        if (busy) return
        val days = editInterval.toIntOrNull()
        if (days == null || days < 1) {
            error = context.getString(R.string.error_interval_required)
            return
        }
        if (formKey == NEW_TASK && editKind == "custom" && editName.isBlank()) {
            error = context.getString(R.string.error_name_required)
            return
        }
        if (formKey == NEW_TASK) {
            busy = true
            scope.launch {
                try {
                    repo.specialCareAddTask(
                        needle = needle,
                        name = editName.trim(),
                        kind = editKind,
                        intervalDays = days,
                        instructions = editInstructions.trim(),
                    )
                    loadTasks()
                    formKey = null
                    error = ""
                    onChanged()
                } catch (e: Exception) {
                    error = context.getString(R.string.error_save, e.message ?: "")
                } finally {
                    busy = false
                }
            }
        } else {
            val taskId = formKey ?: return
            busy = true
            scope.launch {
                try {
                    repo.specialCareUpdateTask(
                        needle = needle,
                        taskId = taskId,
                        name = editName.trim(),
                        intervalDays = days,
                        instructions = editInstructions.trim(),
                        enabled = editEnabled,
                    )
                    loadTasks()
                    formKey = null
                    error = ""
                    onChanged()
                } catch (e: Exception) {
                    error = context.getString(R.string.error_save, e.message ?: "")
                } finally {
                    busy = false
                }
            }
        }
    }

    fun toggleTask(task: JSONObject, checked: Boolean) {
        if (busy) return
        busy = true
        scope.launch {
            try {
                repo.specialCareUpdateTask(
                    needle = needle,
                    taskId = task.optString("task_id"),
                    name = task.optString("stored_name", task.optString("custom_name")),
                    intervalDays = task.optInt("interval_days", 14),
                    instructions = task.optString("stored_instructions"),
                    enabled = checked,
                )
                loadTasks()
                onChanged()
            } catch (e: Exception) {
                error = context.getString(R.string.error_save, e.message ?: "")
            } finally {
                busy = false
            }
        }
    }

    fun removeTask(task: JSONObject) {
        if (busy) return
        busy = true
        scope.launch {
            try {
                repo.specialCareRemoveTask(needle, task.optString("task_id"))
                loadTasks()
                onChanged()
            } catch (e: Exception) {
                error = context.getString(R.string.error_save, e.message ?: "")
            } finally {
                busy = false
            }
        }
    }

    val maxTextHeight = (LocalConfiguration.current.screenHeightDp * 0.58f).dp
    val title = if (formKey == null) {
        "${stringResource(R.string.special_care_tasks)} · $plantName"
    } else if (formKey == NEW_TASK) {
        stringResource(R.string.special_care_add_task)
    } else {
        stringResource(R.string.action_edit)
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(title) },
        text = {
            Column(
                Modifier
                    .fillMaxWidth()
                    .heightIn(max = maxTextHeight)
                    .verticalScroll(rememberScrollState())
            ) {
                if (formKey == null) {
                    if (tasks.isEmpty()) {
                        Text(
                            stringResource(R.string.special_care_none),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    tasks.forEach { task ->
                        val taskId = task.optString("task_id")
                        val isFertilize = taskId == "fertilize"
                        val isEnabled = task.optBoolean("enabled", true)
                        Column(
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 6.dp)
                        ) {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Checkbox(
                                    checked = isEnabled,
                                    enabled = !isFertilize && !busy,
                                    onCheckedChange = { toggleTask(task, it) },
                                )
                                Column(Modifier.weight(1f)) {
                                    Text(
                                        task.optString("name"),
                                        style = MaterialTheme.typography.titleSmall,
                                    )
                                    Text(
                                        stringResource(
                                            R.string.special_care_interval_days,
                                            task.optInt("interval_days", 0),
                                        ),
                                        style = MaterialTheme.typography.bodySmall,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    )
                                    val due = formatDateValue(
                                        context, task.optString("next_due_at")
                                    )
                                    if (!due.isNullOrBlank()) {
                                        Text(
                                            stringResource(
                                                R.string.special_care_next_due,
                                                due,
                                            ),
                                            style = MaterialTheme.typography.bodySmall,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        )
                                    }
                                    val lastDone = formatDateValue(
                                        context, task.optString("last_done_at")
                                    )
                                    if (!lastDone.isNullOrBlank()) {
                                        Text(
                                            stringResource(
                                                R.string.special_care_last_done,
                                                lastDone,
                                            ),
                                            style = MaterialTheme.typography.bodySmall,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        )
                                    }
                                }
                            }
                            if (!isFertilize) {
                                Row(
                                    Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.End,
                                ) {
                                    TextButton(
                                        onClick = { openEdit(task) },
                                        enabled = !busy,
                                    ) { Text(stringResource(R.string.action_edit)) }
                                    TextButton(
                                        onClick = { removeTask(task) },
                                        enabled = !busy,
                                    ) {
                                        Text(
                                            stringResource(R.string.action_delete),
                                            color = MaterialTheme.colorScheme.error,
                                        )
                                    }
                                }
                            }
                        }
                    }
                    TextButton(
                        onClick = ::openNew,
                        enabled = !busy,
                        modifier = Modifier.padding(top = 4.dp),
                    ) { Text(stringResource(R.string.special_care_add_task)) }
                } else {
                    val editingTask = tasks.firstOrNull {
                        it.optString("task_id") == formKey
                    }
                    val isNew = formKey == NEW_TASK
                    val editingIsCustom = if (isNew) {
                        editKind == "custom"
                    } else {
                        editingTask?.optBoolean("is_custom", false) ?: false
                    }
                    if (isNew) {
                        Text(
                            stringResource(R.string.special_care_task_kind),
                            style = MaterialTheme.typography.labelLarge,
                        )
                        Row(
                            Modifier
                                .fillMaxWidth()
                                .horizontalScroll(rememberScrollState())
                                .padding(vertical = 4.dp),
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            kinds.forEach { kind ->
                                val value = kind.optString("kind")
                                FilterChip(
                                    selected = editKind == value,
                                    onClick = {
                                        editKind = value
                                        editInterval = kind.optInt(
                                            "default_interval_days", 14
                                        ).toString()
                                    },
                                    label = { Text(kind.optString("name")) },
                                )
                            }
                        }
                    }
                    if (editingIsCustom) {
                        OutlinedTextField(
                            value = editName,
                            onValueChange = { editName = it },
                            label = { Text(stringResource(R.string.special_care_task_name)) },
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(top = 6.dp),
                            singleLine = true,
                        )
                    }
                    OutlinedTextField(
                        value = editInterval,
                        onValueChange = { editInterval = it },
                        label = { Text(stringResource(R.string.label_interval_base)) },
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 6.dp),
                        singleLine = true,
                    )
                    OutlinedTextField(
                        value = editInstructions,
                        onValueChange = { editInstructions = it },
                        label = {
                            Text(stringResource(R.string.special_care_task_instructions))
                        },
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 6.dp),
                        minLines = 2,
                    )
                    if (!isNew) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Checkbox(
                                checked = editEnabled,
                                onCheckedChange = { editEnabled = it },
                            )
                            Text(
                                stringResource(R.string.special_care_active),
                                style = MaterialTheme.typography.bodyMedium,
                            )
                        }
                    }
                    Row(
                        Modifier
                            .fillMaxWidth()
                            .padding(top = 6.dp),
                        horizontalArrangement = Arrangement.End,
                    ) {
                        TextButton(
                            onClick = {
                                formKey = null
                                error = ""
                            },
                            enabled = !busy,
                        ) { Text(stringResource(R.string.action_cancel)) }
                        Button(
                            onClick = ::saveForm,
                            enabled = !busy,
                            modifier = Modifier.padding(start = 6.dp),
                        ) { Text(stringResource(R.string.action_save)) }
                    }
                }
                if (error.isNotEmpty()) {
                    Text(
                        error,
                        color = MaterialTheme.colorScheme.error,
                        style = MaterialTheme.typography.bodySmall,
                        modifier = Modifier.padding(top = 6.dp),
                    )
                }
            }
        },
        confirmButton = {
            if (formKey == null) {
                TextButton(onClick = onDismiss) {
                    Text(stringResource(R.string.action_close))
                }
            }
        },
    )
}

private const val NEW_TASK = "__new__"
