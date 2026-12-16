package de.waterme

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp

/**
 * Offered when the last three waterings were consistently earlier or later
 * than planned: the plant probably needs a different cycle than the catalogue
 * suggests. Everything shown here is computed in Rust (average gap, average
 * deviation commercially rounded, and the interval that would replace the
 * current one), so this dialog only displays it.
 */
@Composable
fun TrendDialog(
    plantName: String,
    direction: String,
    consecutive: Int,
    averageGapDays: Int,
    currentEffectiveDays: Int,
    newEffectiveDays: Int,
    onApply: () -> Unit,
    onKeep: () -> Unit,
    onDismiss: () -> Unit,
) {
    val whenText = if (direction == "earlier") {
        stringResource(R.string.trend_earlier)
    } else {
        stringResource(R.string.trend_later)
    }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.trend_title)) },
        text = {
            Column {
                Text(
                    stringResource(
                        R.string.trend_message, plantName, consecutive, whenText
                    ),
                    style = MaterialTheme.typography.bodyMedium,
                )
                Spacer(Modifier.height(6.dp))
                Text(
                    stringResource(
                        R.string.trend_offer,
                        averageGapDays,
                        currentEffectiveDays,
                        newEffectiveDays,
                    ),
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
        },
        confirmButton = {
            Button(onClick = onApply) { Text(stringResource(R.string.action_apply)) }
        },
        dismissButton = {
            TextButton(onClick = onKeep) { Text(stringResource(R.string.action_keep)) }
        },
    )
}
