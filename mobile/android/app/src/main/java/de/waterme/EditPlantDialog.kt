package de.waterme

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
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import kotlinx.coroutines.launch
import org.json.JSONObject

/** Edit or remove an existing plant. Every value stays overridable. */
@Composable
fun EditPlantDialog(
    plant: JSONObject,
    repo: WaterMeRepository,
    onDismiss: () -> Unit,
    onSaved: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    // Use the UUID as needle: `find_plant` accepts it, and it stays stable
    // even when the user renames the plant in this dialog.
    val needle = plant.optString("id")
    val schedule = plant.optJSONObject("schedule")

    var name by remember { mutableStateOf(plant.optString("name", "")) }
    var room by remember { mutableStateOf(plant.optString("room", "")) }
    var interval by remember {
        mutableStateOf(
            schedule?.optInt("base_interval_days", 0)
                ?.takeIf { it > 0 }?.toString()
                ?: schedule?.optInt("interval_days", 0)
                    ?.takeIf { it > 0 }?.toString()
                ?: ""
        )
    }
    var amount by remember {
        mutableStateOf(schedule?.optInt("amount_ml", 0)?.takeIf { it > 0 }?.toString() ?: "")
    }
    var fertilizer by remember {
        mutableStateOf(
            plant.optInt("fertilizer_interval_days", 0).takeIf { it > 0 }?.toString() ?: ""
        )
    }
    var careNotes by remember { mutableStateOf(plant.optString("care_notes", "")) }
    var showDeleteConfirm by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf("") }

    val labelInterval = stringResource(R.string.label_interval_base)
    val hintInterval = stringResource(R.string.hint_interval_base)
    val deleteConfirm = stringResource(R.string.delete_confirm)
    val nameRequired = stringResource(R.string.error_name_required)

    fun save() {
        scope.launch {
            try {
                repo.updatePlant(
                    needle = needle,
                    name = name.trim(),
                    room = room,
                    intervalDays = interval.toUIntOrNull(),
                    amountMl = amount.toUIntOrNull(),
                    // Empty or 0 clears the fertilizing interval.
                    fertilizerDays = fertilizer.toUIntOrNull() ?: 0u,
                    careNotes = careNotes,
                )
                onSaved()
            } catch (e: Exception) {
                error = context.getString(R.string.error_save, e.message ?: "")
            }
        }
    }

    fun remove() {
        scope.launch {
            try {
                repo.removePlant(needle)
                onSaved()
            } catch (e: Exception) {
                error = context.getString(R.string.error_generic, e.message ?: "")
            }
        }
    }

    val maxTextHeight = (LocalConfiguration.current.screenHeightDp * 0.58f).dp

    AlertDialog(
        onDismissRequest = onDismiss,
        modifier = Modifier.fillMaxWidth(0.95f),
        properties = DialogProperties(usePlatformDefaultWidth = false),
        title = { Text(stringResource(R.string.dialog_edit_title)) },
        text = {
            Column(
                Modifier
                    .fillMaxWidth()
                    .heightIn(max = maxTextHeight)
                    .verticalScroll(rememberScrollState())
            ) {
                OutlinedTextField(
                    value = name,
                    onValueChange = { name = it },
                    label = { Text(stringResource(R.string.label_name)) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                OutlinedTextField(
                    value = room,
                    onValueChange = { room = it },
                    label = { Text(stringResource(R.string.label_room)) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                OutlinedTextField(
                    value = interval,
                    onValueChange = { interval = it },
                    label = { Text(labelInterval) },
                    supportingText = { Text(hintInterval) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                OutlinedTextField(
                    value = amount,
                    onValueChange = { amount = it },
                    label = { Text(stringResource(R.string.label_amount_ml)) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                OutlinedTextField(
                    value = fertilizer,
                    onValueChange = { fertilizer = it },
                    label = { Text(stringResource(R.string.label_fertilizer_days)) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                OutlinedTextField(
                    value = careNotes,
                    onValueChange = { careNotes = it },
                    label = { Text(stringResource(R.string.label_care_notes)) },
                    modifier = Modifier.fillMaxWidth(),
                    minLines = 3,
                )

                if (showDeleteConfirm) {
                    Text(
                        deleteConfirm,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.error,
                        modifier = Modifier.padding(top = 12.dp),
                    )
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Button(onClick = ::remove, modifier = Modifier.weight(1f)) {
                            Text(stringResource(R.string.action_delete))
                        }
                        TextButton(
                            onClick = { showDeleteConfirm = false },
                            modifier = Modifier.weight(1f),
                        ) { Text(stringResource(R.string.action_cancel)) }
                    }
                } else {
                    TextButton(onClick = { showDeleteConfirm = true }) {
                        Text(
                            stringResource(R.string.action_delete),
                            color = MaterialTheme.colorScheme.error,
                        )
                    }
                }

                if (error.isNotEmpty()) {
                    Text(
                        error,
                        color = MaterialTheme.colorScheme.error,
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
            }
        },
        confirmButton = {
            Button(onClick = {
                if (name.isBlank()) {
                    error = nameRequired
                    return@Button
                }
                save()
            }) { Text(stringResource(R.string.action_save)) }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) }
        },
    )
}
