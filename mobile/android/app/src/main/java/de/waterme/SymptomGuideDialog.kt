package de.waterme

import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import org.json.JSONArray
import org.json.JSONObject

/**
 * Offline symptom guide (#14): a curated list of common houseplant problems.
 * Every text comes localized from Rust (`symptom_guide`), the app only renders
 * it; no network access is needed. Tapping an entry expands its signs,
 * causes, immediate actions and prevention tips.
 */
@Composable
fun SymptomGuideDialog(
    repo: WaterMeRepository,
    onDismiss: () -> Unit,
) {
    var guide by remember { mutableStateOf<JSONObject?>(null) }
    var failed by remember { mutableStateOf(false) }
    var expanded by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(Unit) {
        runCatching { repo.symptomGuide() }
            .onSuccess { guide = it }
            .onFailure { failed = true }
    }

    val maxHeight = (LocalConfiguration.current.screenHeightDp * 0.58f).dp
    val entries = guide?.optJSONArray("entries")
    val disclaimer = guide?.optString("disclaimer").orEmpty()

    AlertDialog(
        onDismissRequest = onDismiss,
        modifier = Modifier.fillMaxWidth(0.95f),
        properties = DialogProperties(usePlatformDefaultWidth = false),
        title = { Text(stringResource(R.string.guide_title)) },
        text = {
            Column(
                Modifier
                    .fillMaxWidth()
                    .heightIn(max = maxHeight)
                    .verticalScroll(rememberScrollState())
            ) {
                when {
                    failed -> Text(
                        stringResource(R.string.guide_failed),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.error,
                    )
                    guide == null -> Box(
                        Modifier
                            .fillMaxWidth()
                            .padding(24.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        CircularProgressIndicator()
                    }
                    else -> {
                        if (disclaimer.isNotBlank()) {
                            Text(
                                disclaimer,
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.padding(bottom = 8.dp),
                            )
                        }
                        if (entries != null) {
                            for (index in 0 until entries.length()) {
                                val entry = entries.optJSONObject(index) ?: continue
                                val id = entry.optString("id")
                                val title = entry.optString("title")
                                val isOpen = expanded == id
                                Column(
                                    Modifier
                                        .fillMaxWidth()
                                        .clickable { expanded = if (isOpen) null else id }
                                        .padding(vertical = 8.dp)
                                ) {
                                    Row(
                                        Modifier.fillMaxWidth(),
                                        verticalAlignment = Alignment.CenterVertically,
                                    ) {
                                        Text(
                                            title,
                                            style = MaterialTheme.typography.titleSmall,
                                            modifier = Modifier.weight(1f),
                                        )
                                        Text(
                                            if (isOpen) "▾" else "▸",
                                            style = MaterialTheme.typography.titleSmall,
                                            color = MaterialTheme.colorScheme.primary,
                                        )
                                    }
                                    if (isOpen) {
                                        GuideSection(
                                            R.string.guide_signs,
                                            entry.optJSONArray("signs"),
                                        )
                                        GuideSection(
                                            R.string.guide_causes,
                                            entry.optJSONArray("causes"),
                                        )
                                        GuideSection(
                                            R.string.guide_actions,
                                            entry.optJSONArray("actions"),
                                        )
                                        GuideSection(
                                            R.string.guide_prevention,
                                            entry.optJSONArray("prevention"),
                                        )
                                    }
                                }
                                if (index < entries.length() - 1) {
                                    Box(
                                        Modifier
                                            .fillMaxWidth()
                                            .height(1.dp)
                                            .background(MaterialTheme.colorScheme.outlineVariant)
                                    )
                                }
                            }
                        }
                    }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_close)) }
        },
    )
}

@Composable
private fun GuideSection(
    @StringRes labelRes: Int,
    items: JSONArray?,
) {
    if (items == null || items.length() == 0) return
    Text(
        stringResource(labelRes),
        style = MaterialTheme.typography.labelLarge,
        color = MaterialTheme.colorScheme.primary,
        modifier = Modifier.padding(top = 8.dp),
    )
    for (index in 0 until items.length()) {
        val value = items.optString(index, "").trim()
        if (value.isNotEmpty()) {
            Text(
                "• $value",
                style = MaterialTheme.typography.bodyMedium,
                modifier = Modifier.padding(top = 2.dp),
            )
        }
    }
}
