package de.waterme

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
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
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import org.json.JSONArray
import org.json.JSONObject

private fun JSONObject.optDoubleOrNull(key: String): Double? =
    if (has(key) && !isNull(key)) optDouble(key, 0.0).takeIf { it.isFinite() } else null

private fun JSONObject.optStringOrNull(key: String): String? =
    if (has(key) && !isNull(key)) optString(key, "").takeIf { it.isNotBlank() } else null

private fun arrayItems(array: JSONArray?): List<JSONObject> {
    if (array == null) return emptyList()
    return (0 until array.length()).mapNotNull { array.optJSONObject(it) }
}

/**
 * Collection overview (#20): all numbers come from `collection_stats` in the
 * Rust core so the UI only formats them.
 */
@Composable
fun CollectionStatsDialog(
    repo: WaterMeRepository,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    var stats by remember { mutableStateOf<JSONObject?>(null) }
    var error by remember { mutableStateOf("") }

    LaunchedEffect(Unit) {
        try {
            stats = repo.collectionStats()
        } catch (e: Exception) {
            error = context.getString(R.string.error_generic, e.message ?: "")
        }
    }

    val maxTextHeight = (LocalConfiguration.current.screenHeightDp * 0.62f).dp
    AlertDialog(
        onDismissRequest = onDismiss,
        modifier = Modifier.fillMaxWidth(0.95f),
        properties = DialogProperties(usePlatformDefaultWidth = false),
        title = { Text(stringResource(R.string.stats_title)) },
        text = {
            Column(
                Modifier
                    .fillMaxWidth()
                    .heightIn(max = maxTextHeight)
                    .verticalScroll(rememberScrollState())
            ) {
                if (error.isNotEmpty()) {
                    Text(
                        error,
                        color = MaterialTheme.colorScheme.error,
                        style = MaterialTheme.typography.bodySmall,
                    )
                }
                val data = stats
                if (data == null && error.isEmpty()) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(24.dp),
                        strokeWidth = 2.dp,
                    )
                }
                if (data != null) {
                    val plantCount = data.optInt("plants", 0)
                    if (plantCount == 0) {
                        Text(
                            stringResource(R.string.stats_empty),
                            style = MaterialTheme.typography.bodyMedium,
                        )
                    }
                    Text(
                        stringResource(
                            R.string.stats_plants,
                            plantCount,
                            data.optInt("archived", 0),
                        ),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    Text(
                        stringResource(
                            R.string.stats_rooms,
                            data.optInt("rooms_count", 0),
                            data.optInt("without_room", 0),
                        ),
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.padding(top = 4.dp),
                    )
                    Text(
                        stringResource(
                            R.string.stats_due,
                            data.optInt("due", 0),
                            data.optInt("overdue", 0),
                        ),
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.padding(top = 4.dp),
                    )
                    Text(
                        stringResource(
                            R.string.stats_special_care,
                            data.optInt("special_care_due", 0),
                            data.optInt("fertilizer_due", 0),
                        ),
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.padding(top = 4.dp),
                    )
                    Text(
                        stringResource(
                            R.string.stats_events,
                            data.optInt("events", 0),
                            data.optInt("watering_events", 0),
                        ),
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.padding(top = 4.dp),
                    )

                    val locations = data.optJSONObject("locations")
                    if (locations != null) {
                        Text(
                            stringResource(
                                R.string.stats_locations,
                                locations.optInt("indoor", 0),
                                locations.optInt("outdoor_seasonal", 0),
                                locations.optInt("outdoor_year_round", 0),
                            ),
                            style = MaterialTheme.typography.bodyMedium,
                            modifier = Modifier.padding(top = 10.dp),
                        )
                    }

                    val next = arrayItems(data.optJSONArray("next_watering"))
                    if (next.isNotEmpty()) {
                        Text(
                            stringResource(R.string.stats_next_watering),
                            style = MaterialTheme.typography.titleSmall,
                            color = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.padding(top = 12.dp),
                        )
                        next.forEach { item ->
                            val name = item.optString("name")
                            val dueText = formatDateValue(context, item.optString("due_at"))
                                ?: item.optString("due_at").take(10)
                            val days = item.optInt("days_until", 0)
                            Text(
                                if (days > 0) {
                                    stringResource(R.string.stats_due_in_days, name, dueText, days)
                                } else {
                                    stringResource(R.string.stats_due_on, name, dueText)
                                },
                                style = MaterialTheme.typography.bodyMedium,
                            )
                        }
                    }

                    val rooms = arrayItems(data.optJSONArray("rooms"))
                    if (rooms.isNotEmpty()) {
                        Text(
                            stringResource(R.string.stats_rooms_header),
                            style = MaterialTheme.typography.titleSmall,
                            color = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.padding(top = 12.dp),
                        )
                        rooms.forEach { room ->
                            Text(
                                stringResource(
                                    R.string.stats_list_item,
                                    room.optString("name"),
                                    room.optInt("count", 0),
                                ),
                                style = MaterialTheme.typography.bodyMedium,
                            )
                        }
                    }

                    val pricedCount = data.optInt("priced_count", 0)
                    if (pricedCount > 0) {
                        val total = formatPriceValue(
                            context,
                            data.optDoubleOrNull("total_price") ?: 0.0,
                        )
                        val average = formatPriceValue(
                            context,
                            data.optDoubleOrNull("average_price") ?: 0.0,
                        )
                        Text(
                            stringResource(R.string.stats_prices, total, pricedCount, average),
                            style = MaterialTheme.typography.bodyMedium,
                            modifier = Modifier.padding(top = 10.dp),
                        )
                    }
                    Text(
                        stringResource(
                            R.string.stats_extras,
                            data.optInt("barcodes", 0),
                            data.optInt("with_location_detail", 0),
                            data.optInt("with_photos", 0),
                        ),
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.padding(top = 10.dp),
                    )
                    Text(
                        stringResource(
                            R.string.stats_notes,
                            data.optInt("with_tags", 0),
                            data.optInt("with_notes", 0),
                        ),
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.padding(top = 4.dp),
                    )
                    val oldest = data.optStringOrNull("oldest_acquired_on")
                    val newest = data.optStringOrNull("newest_acquired_on")
                    if (oldest != null && newest != null) {
                        Text(
                            stringResource(
                                R.string.stats_purchase_dates,
                                formatDateValue(context, oldest) ?: oldest,
                                formatDateValue(context, newest) ?: newest,
                            ),
                            style = MaterialTheme.typography.bodyMedium,
                            modifier = Modifier.padding(top = 4.dp),
                        )
                    }

                    val tags = arrayItems(data.optJSONArray("tags")).take(10)
                    if (tags.isNotEmpty()) {
                        Text(
                            stringResource(R.string.stats_tags_header),
                            style = MaterialTheme.typography.titleSmall,
                            color = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.padding(top = 12.dp),
                        )
                        tags.forEach { tag ->
                            Text(
                                stringResource(
                                    R.string.stats_list_item,
                                    tag.optString("name"),
                                    tag.optInt("count", 0),
                                ),
                                style = MaterialTheme.typography.bodyMedium,
                            )
                        }
                    }
                    val species = arrayItems(data.optJSONArray("species")).take(8)
                    if (species.isNotEmpty()) {
                        Text(
                            stringResource(R.string.stats_species_header),
                            style = MaterialTheme.typography.titleSmall,
                            color = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.padding(top = 12.dp),
                        )
                        species.forEach { entry ->
                            Text(
                                stringResource(
                                    R.string.stats_list_item,
                                    entry.optString("name"),
                                    entry.optInt("count", 0),
                                ),
                                style = MaterialTheme.typography.bodyMedium,
                            )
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
