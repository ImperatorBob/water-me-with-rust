package de.waterme

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp

/** "Postpone watering" offers the same window as the Rust core. */
private val SNOOZE_DAYS = 1..10

/**
 * Shown when the soil is still wetter than expected: the next watering moves
 * 1-10 days into the future without counting as a watering, so the cycle does
 * not restart. The Rust side clamps to the same window.
 */
@Composable
fun SnoozeDialog(
    plantName: String,
    onDismiss: () -> Unit,
    onPick: (Int) -> Unit,
) {
    val maxTextHeight = (LocalConfiguration.current.screenHeightDp * 0.58).dp
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.snooze_title)) },
        text = {
            Column(
                Modifier
                    .heightIn(max = maxTextHeight)
                    .verticalScroll(rememberScrollState())
            ) {
                Text(
                    stringResource(R.string.snooze_hint, plantName),
                    style = MaterialTheme.typography.bodyMedium,
                )
                // Two rows of five: no plural forms needed, the hint names the unit.
                SNOOZE_DAYS.chunked(5).forEach { row ->
                    Row(Modifier.fillMaxWidth()) {
                        row.forEach { days ->
                            FilterChip(
                                selected = false,
                                onClick = { onPick(days) },
                                label = { Text(days.toString()) },
                                modifier = Modifier
                                    .weight(1f)
                                    .padding(top = 6.dp),
                            )
                        }
                    }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) {
                Text(stringResource(R.string.action_cancel))
            }
        },
    )
}
