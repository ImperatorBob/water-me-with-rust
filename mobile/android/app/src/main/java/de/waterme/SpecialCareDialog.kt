package de.waterme

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.json.JSONObject

/**
 * Shows one due special-care task with its instructions. "Erledigt" records an
 * append-only completion and advances to the next due task of the plant;
 * "Später erinnern" snoozes only this task by [SPECIAL_CARE_SNOOZE_DAYS] days. All numbers
 * and dates come from Rust.
 */
@Composable
fun SpecialCareDialog(
    plantName: String,
    tasks: List<JSONObject>,
    busy: Boolean,
    onDone: (JSONObject) -> Unit,
    onSnooze: (JSONObject, Int) -> Unit,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val task = tasks.firstOrNull() ?: return
    val label = stringResource(R.string.action_special_care)
    val name = task.optString("name")
    val instructions = task.optString("instructions")
    val dueText = formatDateValue(context, task.optString("due_at"))
    val dueLabel = dueText?.let { stringResource(R.string.special_care_due_label, it) }
    val maxHeight = (LocalConfiguration.current.screenHeightDp * 0.58f).dp

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("$label · $plantName") },
        text = {
            Column(
                Modifier
                    .fillMaxWidth()
                    .heightIn(max = maxHeight)
                    .verticalScroll(rememberScrollState())
            ) {
                if (tasks.size > 1) {
                    Text(
                        stringResource(R.string.special_care_remaining, tasks.size),
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.primary,
                    )
                }
                Text(
                    name,
                    style = MaterialTheme.typography.titleMedium,
                    modifier = Modifier.padding(top = 4.dp),
                )
                if (dueLabel != null) {
                    val overdue = task.optInt("days_overdue", 0)
                    val dueLine = if (overdue > 0) {
                        "$dueLabel · ${stringResource(R.string.calendar_overdue)}"
                    } else {
                        dueLabel
                    }
                    Text(
                        dueLine,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                if (instructions.isNotBlank()) {
                    Text(
                        instructions,
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.padding(top = 8.dp),
                    )
                }
                val room = task.optString("room", "").trim()
                if (room.isNotEmpty()) {
                    Text(
                        "${stringResource(R.string.label_room)}: $room",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(top = 6.dp),
                    )
                }
            }
        },
        confirmButton = {
            Button(
                onClick = { onDone(task) },
                enabled = !busy,
            ) { Text(stringResource(R.string.special_care_done)) }
        },
        dismissButton = {
            TextButton(
                onClick = { onSnooze(task, SPECIAL_CARE_SNOOZE_DAYS) },
                enabled = !busy,
            ) { Text(stringResource(R.string.special_care_snooze)) }
        },
    )
}

/** Mirrors the notification quick-action snooze window. */
const val SPECIAL_CARE_SNOOZE_DAYS = 3

/** Small helper to decide whether the due list still has tasks for a plant. */
fun List<JSONObject>.forPlant(plantId: String): List<JSONObject> =
    filter { it.optString("plant_id") == plantId }
