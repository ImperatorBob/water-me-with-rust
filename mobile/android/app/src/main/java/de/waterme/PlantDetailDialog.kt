package de.waterme

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import org.json.JSONObject
import java.io.File

/**
 * Read-only view opened by tapping a plant row: narrow cropped photo band,
 * stored care tips and the last watering/fertilizing dates. The Edit button
 * hands over to [EditPlantDialog]; everything stays read-only here.
 */
@Composable
fun PlantDetailDialog(
    plant: JSONObject,
    lastDates: JSONObject?,
    onDismiss: () -> Unit,
    onEdit: () -> Unit,
    onOpenGuide: () -> Unit,
    diaryEnabled: Boolean = false,
    extraFieldsEnabled: Boolean = false,
    onOpenDiary: () -> Unit = {},
    onOpenLightMeter: () -> Unit = {},
) {
    val name = plant.optString("name")
    val species = plant.optString("species_display").takeIf { it.isNotBlank() }
    val room = plant.optString("room").takeIf { it.isNotBlank() }
    val notes = plant.optString("care_notes").takeIf { it.isNotBlank() }
    val toxicity = plant.optString("toxicity", "")
    val toxicityLabel = plant.optString("toxicity_label", "").takeIf { it.isNotBlank() }
    val toxicityNote = plant.optString("toxicity_note", "")
    val toxicityWarning = toxicity == "toxic" || toxicity == "mildly_toxic"
    val advice = plant.optJSONObject("watering_advice")
    val potDiameter = plant.optInt("pot_size_cm", 0).takeIf { it > 0 }
    val potHeight = plant.optInt("pot_height_cm", 0).takeIf { it > 0 }
    val potMaterial = plant.optString("pot_material", "").takeIf { it.isNotBlank() }
    val drainage = if (plant.has("drainage") && !plant.isNull("drainage")) {
        plant.optBoolean("drainage")
    } else {
        null
    }
    val substrate = plant.optString("substrate", "").takeIf { it.isNotBlank() }
    val potMaterialLabel = when (potMaterial) {
        "terracotta" -> stringResource(R.string.pot_terracotta)
        "plastic" -> stringResource(R.string.pot_plastic)
        else -> null
    }
    val substrateLabel = when (substrate) {
        "peat_based" -> stringResource(R.string.substrate_peat)
        "mineral" -> stringResource(R.string.substrate_mineral)
        "cactus" -> stringResource(R.string.substrate_cactus)
        "orchid_bark" -> stringResource(R.string.substrate_orchid)
        else -> null
    }
    val photoRaw = plant.optString("photo_path", "")
    val hasPhoto = remember(photoRaw) {
        photoRaw.isNotBlank() && File(photoRaw).isFile
    }
    val focusX = plant.optDouble("photo_focus_x", 0.5).toFloat().coerceIn(0f, 1f)
    val focusY = plant.optDouble("photo_focus_y", 0.5).toFloat().coerceIn(0f, 1f)

    fun dateOf(key: String): String? {
        val value = lastDates?.opt(key) ?: return null
        return (value as? String)?.takeIf { it.length >= 10 }?.substring(0, 10)
    }

    val noDate = stringResource(R.string.detail_no_date)
    val maxTextHeight = (LocalConfiguration.current.screenHeightDp * 0.58f).dp
    val context = LocalContext.current
    val careTasks = lastDates?.optJSONArray("special_care_tasks")
    val careTasksEnabled = lastDates?.optBoolean("special_care_enabled", true) ?: true

    AlertDialog(
        onDismissRequest = onDismiss,
        modifier = Modifier.fillMaxWidth(0.95f),
        properties = DialogProperties(usePlatformDefaultWidth = false),
        title = {
            Column {
                Text(name)
                if (species != null) {
                    Text(
                        species,
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
        },
        text = {
            Column(
                Modifier
                    .fillMaxWidth()
                    .heightIn(max = maxTextHeight)
                    .verticalScroll(rememberScrollState())
            ) {
                if (hasPhoto) {
                    PlantPhoto(
                        path = photoRaw,
                        focusX = focusX,
                        focusY = focusY,
                        modifier = Modifier
                            .fillMaxWidth()
                            .height(110.dp)
                            .clip(RoundedCornerShape(12.dp)),
                    )
                }
                if (room != null) {
                    Text(
                        "${stringResource(R.string.label_room)}: $room",
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.padding(top = 10.dp),
                    )
                }
                if (extraFieldsEnabled) {
                    PlantExtraFieldsDetails(plant)
                }
                if (toxicityLabel != null) {
                    Text(
                        (if (toxicityWarning) "⚠ " else "") + toxicityLabel,
                        style = MaterialTheme.typography.labelLarge,
                        color = if (toxicityWarning) {
                            MaterialTheme.colorScheme.error
                        } else {
                            MaterialTheme.colorScheme.onSurface
                        },
                        modifier = Modifier.padding(top = 12.dp),
                    )
                    if (toxicityNote.isNotBlank()) {
                        Text(
                            toxicityNote,
                            style = MaterialTheme.typography.bodySmall,
                            color = if (toxicityWarning) {
                                MaterialTheme.colorScheme.error
                            } else {
                                MaterialTheme.colorScheme.onSurfaceVariant
                            },
                            modifier = Modifier.padding(top = 2.dp),
                        )
                    }
                }
                if (potDiameter != null || potHeight != null || potMaterialLabel != null ||
                    drainage != null || substrateLabel != null
                ) {
                    Text(
                        stringResource(R.string.label_pot_material).substringBefore(" ("),
                        style = MaterialTheme.typography.labelLarge,
                        modifier = Modifier.padding(top = 12.dp),
                    )
                    if (potDiameter != null) {
                        Text(
                            "${stringResource(R.string.label_pot_diameter)}: $potDiameter cm",
                            style = MaterialTheme.typography.bodyMedium,
                        )
                    }
                    if (potHeight != null) {
                        Text(
                            "${stringResource(R.string.label_pot_height)}: $potHeight cm",
                            style = MaterialTheme.typography.bodyMedium,
                        )
                    }
                    if (potMaterialLabel != null) {
                        Text(
                            "${stringResource(R.string.label_pot_material)}: $potMaterialLabel",
                            style = MaterialTheme.typography.bodyMedium,
                        )
                    }
                    if (drainage != null) {
                        val drainLabel = stringResource(
                            if (drainage) R.string.drainage_yes else R.string.drainage_no
                        )
                        Text(
                            "${stringResource(R.string.label_drainage)}: $drainLabel",
                            style = MaterialTheme.typography.bodyMedium,
                        )
                    }
                    if (substrateLabel != null) {
                        Text(
                            "${stringResource(R.string.label_substrate)}: $substrateLabel",
                            style = MaterialTheme.typography.bodyMedium,
                        )
                    }
                }
                if (advice != null) {
                    WateringAdviceDetails(advice)
                }
                if (notes != null) {
                    Text(
                        stringResource(R.string.label_care_notes),
                        style = MaterialTheme.typography.labelLarge,
                        modifier = Modifier.padding(top = 12.dp),
                    )
                    Text(
                        notes,
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.padding(top = 2.dp),
                    )
                }
                Text(
                    stringResource(R.string.label_last_watered),
                    style = MaterialTheme.typography.labelLarge,
                    modifier = Modifier.padding(top = 12.dp),
                )
                Text(
                    dateOf("last_watered_at") ?: noDate,
                    style = MaterialTheme.typography.bodyMedium,
                )
                Text(
                    stringResource(R.string.label_last_fertilized),
                    style = MaterialTheme.typography.labelLarge,
                    modifier = Modifier.padding(top = 8.dp),
                )
                Text(
                    dateOf("last_fertilized_at") ?: noDate,
                    style = MaterialTheme.typography.bodyMedium,
                )
                if (careTasksEnabled && careTasks != null && careTasks.length() > 0) {
                    Text(
                        stringResource(R.string.special_care_tasks),
                        style = MaterialTheme.typography.labelLarge,
                        modifier = Modifier.padding(top = 12.dp),
                    )
                    for (i in 0 until careTasks.length()) {
                        val task = careTasks.optJSONObject(i) ?: continue
                        val taskName = task.optString("name")
                        val due = formatDateValue(context, task.optString("next_due_at"))
                        Text(
                            if (due.isNullOrBlank()) taskName else "$taskName · $due",
                            style = MaterialTheme.typography.bodyMedium,
                        )
                    }
                }
                if (diaryEnabled) {
                    TextButton(
                        onClick = onOpenDiary,
                        modifier = Modifier.padding(top = 4.dp),
                    ) {
                        Text(stringResource(R.string.diary_action))
                    }
                }
                TextButton(
                    onClick = onOpenLightMeter,
                    modifier = Modifier.padding(top = 4.dp),
                ) {
                    Text(stringResource(R.string.action_light_meter))
                }
                TextButton(
                    onClick = onOpenGuide,
                    modifier = Modifier.padding(top = 8.dp),
                ) {
                    Text(stringResource(R.string.detail_open_guide))
                }
            }
        },
        confirmButton = {
            Button(onClick = onEdit) { Text(stringResource(R.string.action_edit)) }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_close)) }
        },
    )
}
