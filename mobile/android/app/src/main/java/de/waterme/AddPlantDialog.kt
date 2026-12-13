package de.waterme

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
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
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.core.content.FileProvider
import kotlinx.coroutines.launch
import org.json.JSONObject
import java.io.File

/**
 * Add-a-plant form. Species autocomplete comes from the researched catalogue,
 * all values are pre-filled but editable, and the photo is taken *here*
 * (not afterwards, unlike the original app).
 *
 * All UI text comes from string resources (de/en). The Rust catalogue
 * returns language-neutral enum keys (season, water_quality); the labels are
 * resolved here so the same JSON shape works for every language.
 */
@Composable
fun AddPlantDialog(
    repo: WaterMeRepository,
    country: String,
    month: Int,
    onDismiss: () -> Unit,
    onSaved: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()

    // Static labels and enum labels are resolved at composition time; they are
    // plain Strings so they can also be used inside coroutine callbacks.
    val labelSpecies = stringResource(R.string.label_species)
    val labelRoom = stringResource(R.string.label_room)
    val labelInterval = stringResource(R.string.label_interval_base)
    val labelAmount = stringResource(R.string.label_amount_ml)
    val labelFertilizer = stringResource(R.string.label_fertilizer_days)
    val labelCareNotes = stringResource(R.string.label_care_notes)
    val takePhoto = stringResource(R.string.action_take_photo)
    val retakePhoto = stringResource(R.string.action_retake_photo)
    val nameRequired = stringResource(R.string.error_name_required)
    val seasonSpring = stringResource(R.string.season_spring)
    val seasonSummer = stringResource(R.string.season_summer)
    val seasonAutumn = stringResource(R.string.season_autumn)
    val seasonWinter = stringResource(R.string.season_winter)
    val waterTap = stringResource(R.string.water_tap)
    val waterFiltered = stringResource(R.string.water_filtered)
    val waterDistilled = stringResource(R.string.water_distilled)

    var name by remember { mutableStateOf("") }
    var room by remember { mutableStateOf("") }
    var speciesQuery by remember { mutableStateOf("") }
    var selectedKey by remember { mutableStateOf<String?>(null) }
    var suggestions by remember { mutableStateOf<List<JSONObject>>(emptyList()) }
    var interval by remember { mutableStateOf("") }
    var amount by remember { mutableStateOf("") }
    var fertilizer by remember { mutableStateOf("") }
    var careNotes by remember { mutableStateOf("") }
    var climateInfo by remember { mutableStateOf("") }
    var photoPath by remember { mutableStateOf<String?>(null) }
    var error by remember { mutableStateOf("") }

    var cameraUri by remember { mutableStateOf<Uri?>(null) }
    val takePicture = rememberLauncherForActivityResult(
        ActivityResultContracts.TakePicture()
    ) { success ->
        if (success) photoPath = cameraUri?.path
    }

    fun launchCamera() {
        val file = File(context.cacheDir, "photos/plant-${System.currentTimeMillis()}.jpg")
        file.parentFile?.mkdirs()
        val uri = FileProvider.getUriForFile(
            context, "${context.packageName}.fileprovider", file
        )
        cameraUri = uri
        takePicture.launch(uri)
    }

    LaunchedEffect(Unit) {
        repo.configureClimate(country)
    }

    // Live suggestions while typing.
    LaunchedEffect(speciesQuery) {
        if (speciesQuery.isBlank()) {
            suggestions = emptyList()
            return@LaunchedEffect
        }
        try {
            val array = repo.speciesSuggest(speciesQuery)
            suggestions = (0 until array.length()).map { array.getJSONObject(it) }
        } catch (e: Exception) {
            error = context.getString(R.string.error_suggestions, e.message ?: "")
        }
    }

    fun applySpecies(item: JSONObject) {
        val key = item.optString("key")
        selectedKey = key
        speciesQuery = item.optString("display_name")
        suggestions = emptyList()
        scope.launch {
            try {
                val catalog = repo.speciesCatalog(country, month)
                for (i in 0 until catalog.length()) {
                    val entry = catalog.getJSONObject(i)
                    if (entry.optString("key") != key) continue
                    // Das Feld ist das stabile BASISINTERVALL; Land+Monat
                    // werden jeden Monat automatisch neu berechnet.
                    interval = entry.optInt("watering_interval_days").toString()
                    amount = entry.optInt("amount_ml").toString()
                    val fert = entry.optInt("fertilizer_interval_days", 0)
                    fertilizer = if (fert > 0) fert.toString() else ""
                    careNotes = entry.optString("care_notes")

                    val seasonKey = entry.optString("season")
                    val seasonLabel = when (seasonKey) {
                        "spring" -> seasonSpring
                        "summer" -> seasonSummer
                        "autumn" -> seasonAutumn
                        "winter" -> seasonWinter
                        else -> seasonKey
                    }
                    val waterQualityKey = entry.optString("water_quality")
                    val waterLabel = when (waterQualityKey) {
                        "tap" -> waterTap
                        "filtered" -> waterFiltered
                        "distilled" -> waterDistilled
                        else -> waterQualityKey
                    }
                    climateInfo = context.getString(
                        R.string.climate_line,
                        country,
                        month,
                        seasonLabel,
                        entry.optInt("recommended_interval_days"),
                        waterLabel,
                    ) + "\n" + context.getString(
                        R.string.season_profile,
                        entry.optInt("spring_days"),
                        entry.optInt("summer_days"),
                        entry.optInt("autumn_days"),
                        entry.optInt("winter_days"),
                    )
                    break
                }
            } catch (e: Exception) {
                error = context.getString(R.string.error_catalog, e.message ?: "")
            }
        }
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.dialog_add_title)) },
        text = {
            Column(
                Modifier
                    .fillMaxWidth()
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
                    value = speciesQuery,
                    onValueChange = {
                        speciesQuery = it
                        selectedKey = null
                    },
                    label = { Text(labelSpecies) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                suggestions.take(5).forEach { item ->
                    Text(
                        context.getString(
                            R.string.suggestion_item,
                            item.optString("display_name"),
                            item.optString("botanical_name"),
                        ),
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable { applySpecies(item) }
                            .padding(vertical = 4.dp, horizontal = 8.dp),
                    )
                }
                OutlinedTextField(
                    value = room,
                    onValueChange = { room = it },
                    label = { Text(labelRoom) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                if (climateInfo.isNotEmpty()) {
                    Text(climateInfo, Modifier.padding(vertical = 4.dp))
                }
                OutlinedTextField(
                    value = interval,
                    onValueChange = { interval = it },
                    label = { Text(labelInterval) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                OutlinedTextField(
                    value = amount,
                    onValueChange = { amount = it },
                    label = { Text(labelAmount) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                OutlinedTextField(
                    value = fertilizer,
                    onValueChange = { fertilizer = it },
                    label = { Text(labelFertilizer) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                OutlinedTextField(
                    value = careNotes,
                    onValueChange = { careNotes = it },
                    label = { Text(labelCareNotes) },
                    modifier = Modifier.fillMaxWidth(),
                )
                TextButton(onClick = ::launchCamera) {
                    Text(if (photoPath == null) takePhoto else retakePhoto)
                }
                if (photoPath != null) {
                    Text(context.getString(R.string.photo_saved, photoPath))
                }
                if (error.isNotEmpty()) {
                    Text(error, Modifier.padding(top = 4.dp))
                }
            }
        },
        confirmButton = {
            Button(onClick = {
                if (name.isBlank()) {
                    error = nameRequired
                    return@Button
                }
                scope.launch {
                    try {
                        repo.addPlant(
                            name = name.trim(),
                            speciesKey = selectedKey,
                            room = room.ifBlank { null },
                            intervalDays = interval.toUIntOrNull(),
                            amountMl = amount.toUIntOrNull(),
                            fertilizerDays = fertilizer.toUIntOrNull(),
                            photoPath = photoPath,
                            careNotes = careNotes.ifBlank { null },
                        )
                        onSaved()
                    } catch (e: Exception) {
                        error = context.getString(R.string.error_save, e.message ?: "")
                    }
                }
            }) { Text(stringResource(R.string.action_save)) }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_cancel)) }
        },
    )
}
