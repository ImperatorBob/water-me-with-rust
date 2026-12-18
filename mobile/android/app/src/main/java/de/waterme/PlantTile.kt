package de.waterme

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import org.json.JSONObject
import java.io.File

/**
 * Tile for the adaptive multi-column plant grid (#19) shown on tablets and
 * landscape/windowed layouts (content width >= 600 dp). Reuses the same
 * actions and visual language as the phone list row.
 */
@Composable
fun PlantTile(
    plant: JSONObject,
    scheduleEntry: JSONObject?,
    overdue: Boolean,
    plantDue: Boolean,
    specialCareCount: Int,
    selectionMode: Boolean,
    selected: Boolean,
    diaryEnabled: Boolean,
    onOpen: () -> Unit,
    onToggleSelection: () -> Unit,
    onWater: () -> Unit,
    onSnooze: () -> Unit,
    onSpecialCare: () -> Unit,
    onOpenDiary: () -> Unit,
) {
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
    val hasPhoto = remember(photo) { photo.isNotBlank() && File(photo).isFile }
    val headerText = if (hasPhoto) Color.White else content
    val diaryLabel = stringResource(R.string.diary_action)
    val snoozeLabel = stringResource(R.string.action_snooze)

    Card(
        modifier = Modifier
            .fillMaxWidth()
            .clickable {
                if (selectionMode) onToggleSelection() else onOpen()
            },
        colors = CardDefaults.cardColors(containerColor = container),
        border = if (selectionMode && selected) {
            BorderStroke(2.dp, MaterialTheme.colorScheme.primary)
        } else {
            null
        },
    ) {
        Column {
            Box(
                Modifier
                    .fillMaxWidth()
                    .height(128.dp)
                    .background(
                        if (hasPhoto) Color.Transparent else MaterialTheme.colorScheme.surfaceVariant
                    )
            ) {
                if (hasPhoto) {
                    PlantPhoto(
                        path = photo,
                        modifier = Modifier.matchParentSize(),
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
                Row(
                    Modifier
                        .fillMaxWidth()
                        .padding(6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    if (selectionMode) {
                        Text(
                            if (selected) "☑" else "☐",
                            style = MaterialTheme.typography.titleLarge,
                            color = headerText,
                        )
                    }
                    Spacer(Modifier.weight(1f))
                    if (diaryEnabled && !selectionMode) {
                        Text(
                            "📔",
                            style = MaterialTheme.typography.titleMedium,
                            color = headerText,
                            modifier = Modifier
                                .clickable { onOpenDiary() }
                                .semantics { contentDescription = diaryLabel }
                                .padding(4.dp),
                        )
                    }
                }
                Column(
                    Modifier
                        .align(Alignment.BottomStart)
                        .padding(horizontal = 8.dp, vertical = 6.dp)
                ) {
                    Text(
                        plant.optString("name"),
                        style = MaterialTheme.typography.titleMedium,
                        color = headerText,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                    )
                    val room = plant.optString("room", "").trim()
                    val locationTag = when (plant.optString("location", "indoor")) {
                        "outdoor_seasonal" -> stringResource(R.string.location_seasonal)
                        "outdoor_year_round" -> stringResource(R.string.location_year_round)
                        else -> null
                    }
                    val subtitle = listOfNotNull(
                        room.takeIf { it.isNotEmpty() },
                        locationTag,
                    ).joinToString(" · ")
                    if (subtitle.isNotEmpty()) {
                        Text(
                            subtitle,
                            style = MaterialTheme.typography.bodySmall,
                            color = headerText.copy(alpha = 0.85f),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }
            Column(Modifier.padding(8.dp)) {
                val summary = stringResource(
                    R.string.schedule_summary,
                    scheduleEntry?.optInt("interval_days", 0) ?: 0,
                    scheduleEntry?.optInt("amount_ml", 0) ?: 0,
                )
                Text(
                    summary,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                if (!selectionMode) {
                    Spacer(Modifier.height(6.dp))
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Button(
                            onClick = onWater,
                            colors = ButtonDefaults.buttonColors(
                                containerColor = WaterBlue,
                                contentColor = Color.White,
                            ),
                            contentPadding = PaddingValues(horizontal = 10.dp, vertical = 6.dp),
                        ) {
                            Text(
                                stringResource(R.string.action_water),
                                style = MaterialTheme.typography.labelSmall,
                            )
                        }
                        if (plantDue) {
                            Button(
                                onClick = onSnooze,
                                colors = ButtonDefaults.buttonColors(
                                    containerColor = SnoozeGrey,
                                    contentColor = Color.White,
                                ),
                                contentPadding = PaddingValues(horizontal = 8.dp, vertical = 6.dp),
                                modifier = Modifier.semantics {
                                    contentDescription = snoozeLabel
                                },
                            ) {
                                Text(
                                    "⏰",
                                    style = MaterialTheme.typography.labelSmall,
                                )
                            }
                        }
                    }
                    if (specialCareCount > 0) {
                        Spacer(Modifier.height(4.dp))
                        Button(
                            onClick = onSpecialCare,
                            colors = ButtonDefaults.buttonColors(
                                containerColor = FertilizeBrown,
                                contentColor = Color.White,
                            ),
                            contentPadding = PaddingValues(horizontal = 8.dp, vertical = 6.dp),
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Text(
                                stringResource(R.string.action_special_care),
                                style = MaterialTheme.typography.labelSmall,
                            )
                            Spacer(Modifier.width(6.dp))
                            Box(
                                Modifier
                                    .size(18.dp)
                                    .background(Color.White, CircleShape),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(
                                    specialCareCount.toString(),
                                    color = FertilizeBrown,
                                    style = MaterialTheme.typography.labelSmall,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}
