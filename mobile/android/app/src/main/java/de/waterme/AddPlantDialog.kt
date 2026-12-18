package de.waterme

import android.app.DatePickerDialog
import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import androidx.core.content.FileProvider
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.File
import java.util.Calendar

/**
 * Add-a-plant form. Species autocomplete comes from the researched catalogue,
 * all values are pre-filled but editable, the photo can come from the camera
 * OR the gallery (explicit choice), and an optional "last watered" date seeds
 * the initial watering event so the plant starts in the right cycle.
 *
 * All UI text comes from string resources; enum keys from the Rust catalogue
 * are resolved here so the same JSON shape works in every language.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AddPlantDialog(
    repo: WaterMeRepository,
    country: String,
    month: Int,
    rooms: List<String> = emptyList(),
    extraFieldsEnabled: Boolean = false,
    onDismiss: () -> Unit,
    onSaved: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()

    // Static labels are resolved at composition time so they can also be used
    // inside coroutine/activity-result callbacks.
    val labelSpecies = stringResource(R.string.label_species)
    val labelRoom = stringResource(R.string.label_room)
    val labelLocation = stringResource(R.string.label_location)
    val locationHint = stringResource(R.string.location_hint)
    val locationIndoor = stringResource(R.string.location_indoor)
    val locationSeasonal = stringResource(R.string.location_seasonal)
    val locationYearRound = stringResource(R.string.location_year_round)
    val labelLight = stringResource(R.string.label_light)
    val lightLow = stringResource(R.string.light_low)
    val lightIndirect = stringResource(R.string.light_indirect)
    val lightBright = stringResource(R.string.light_bright)
    val lightDirect = stringResource(R.string.light_direct)
    val lightHint = stringResource(R.string.light_hint)
    val labelHeated = stringResource(R.string.label_heated_in_winter)
    val heatedHint = stringResource(R.string.heated_hint)
    val labelInterval = stringResource(R.string.label_interval_base)
    val hintInterval = stringResource(R.string.hint_interval_base)
    val labelAmount = stringResource(R.string.label_amount_ml)
    val labelFertilizer = stringResource(R.string.label_fertilizer_days)
    val labelCareNotes = stringResource(R.string.label_care_notes)
    val photoSourceTitle = stringResource(R.string.photo_source_title)
    val actionCamera = stringResource(R.string.action_camera)
    val actionGallery = stringResource(R.string.action_gallery)
    val labelLastWatered = stringResource(R.string.label_last_watered)
    val hintLastWatered = stringResource(R.string.hint_last_watered)
    val labelLastFertilized = stringResource(R.string.label_last_fertilized)
    val hintLastFertilized = stringResource(R.string.hint_last_fertilized)
    val actionPickDate = stringResource(R.string.action_pick_date)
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
    var location by remember { mutableStateOf("indoor") }
    var airConditioned by remember { mutableStateOf(false) }
    var light by remember { mutableStateOf("indirect") }
    var heatedInWinter by remember { mutableStateOf(false) }
    var speciesQuery by remember { mutableStateOf("") }
    var selectedKey by remember { mutableStateOf<String?>(null) }
    var suggestions by remember { mutableStateOf<List<JSONObject>>(emptyList()) }
    var interval by remember { mutableStateOf("") }
    var amount by remember { mutableStateOf("") }
    var fertilizer by remember { mutableStateOf("") }
    var careNotes by remember { mutableStateOf("") }
    var climateInfo by remember { mutableStateOf("") }
    var toxicityText by remember { mutableStateOf("") }
    var toxicityWarning by remember { mutableStateOf(false) }
    var showLightMeter by remember { mutableStateOf(false) }
    var potDiameter by remember { mutableStateOf("") }
    var potHeight by remember { mutableStateOf("") }
    var potMaterial by remember { mutableStateOf<String?>(null) }
    var drainage by remember { mutableStateOf<Boolean?>(null) }
    var substrate by remember { mutableStateOf<String?>(null) }
    var wateringAdvice by remember { mutableStateOf<JSONObject?>(null) }
    var photoPath by remember { mutableStateOf<String?>(null) }
    var focusX by remember { mutableStateOf(0.5f) }
    var focusY by remember { mutableStateOf(0.5f) }
    var lastWateredAt by remember { mutableStateOf<String?>(null) }
    var lastFertilizedAt by remember { mutableStateOf<String?>(null) }
    // Optional collection fields (#20), only editable while enabled.
    var locationDetail by remember { mutableStateOf("") }
    var barcode by remember { mutableStateOf("") }
    var price by remember { mutableStateOf("") }
    var acquiredOn by remember { mutableStateOf<String?>(null) }
    var tags by remember { mutableStateOf("") }
    var notes by remember { mutableStateOf("") }
    var error by remember { mutableStateOf("") }
    var confirmDiscard by remember { mutableStateOf(false) }

    // Absolute path of the file the camera is currently writing. A
    // FileProvider content:// Uri has a *fake* .path — using that was the
    // source of the crash / broken photo on retry.
    var pendingPhotoPath by remember { mutableStateOf<String?>(null) }

    val takePicture = rememberLauncherForActivityResult(
        ActivityResultContracts.TakePicture()
    ) { success ->
        val captured = pendingPhotoPath
        pendingPhotoPath = null
        if (!success || captured == null) {
            if (captured != null) File(captured).delete()
            return@rememberLauncherForActivityResult
        }
        scope.launch {
            try {
                // Compress + move into filesDir/photos so the cache cleanup of
                // the system cannot remove the photo later.
                val saved = withContext(Dispatchers.IO) {
                    PhotoStore.saveFromFile(context, File(captured))
                }
                File(captured).delete()
                photoPath?.let { old -> runCatching { File(old).delete() } }
                photoPath = saved.absolutePath
                focusX = 0.5f
                focusY = 0.5f
                error = ""
            } catch (e: Exception) {
                error = context.getString(R.string.error_generic, e.message ?: "")
            }
        }
    }

    val pickImage = rememberLauncherForActivityResult(
        ActivityResultContracts.GetContent()
    ) { uri: Uri? ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch {
            try {
                // Copy into our own files dir, compressed + resized: gallery
                // URIs are only temporarily readable and would store huge files.
                val saved = withContext(Dispatchers.IO) {
                    PhotoStore.saveFromUri(context, uri)
                }
                photoPath?.let { old -> runCatching { File(old).delete() } }
                photoPath = saved.absolutePath
                focusX = 0.5f
                focusY = 0.5f
                error = ""
            } catch (e: Exception) {
                error = context.getString(R.string.error_generic, e.message ?: "")
            }
        }
    }

    fun launchCamera() {
        try {
            val file = File(context.cacheDir, "photos/plant-${System.currentTimeMillis()}.jpg")
            file.parentFile?.mkdirs()
            file.createNewFile()
            val uri = FileProvider.getUriForFile(
                context, "${context.packageName}.fileprovider", file
            )
            pendingPhotoPath = file.absolutePath
            error = ""
            takePicture.launch(uri)
        } catch (e: Exception) {
            pendingPhotoPath = null
            error = context.getString(R.string.error_generic, e.message ?: "")
        }
    }

    fun launchGallery() {
        try {
            error = ""
            pickImage.launch("image/*")
        } catch (e: Exception) {
            error = context.getString(R.string.error_generic, e.message ?: "")
        }
    }

    fun showDatePicker(onPicked: (String) -> Unit) {
        val cal = Calendar.getInstance()
        DatePickerDialog(
            context,
            { _, year, monthOfYear, dayOfMonth ->
                onPicked("%04d-%02d-%02d".format(year, monthOfYear + 1, dayOfMonth))
            },
            cal.get(Calendar.YEAR),
            cal.get(Calendar.MONTH),
            cal.get(Calendar.DAY_OF_MONTH),
        ).apply {
            datePicker.maxDate = System.currentTimeMillis()
            show()
        }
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

    /**
     * Catalogue entry for the selected species. The recommendation depends on
     * where the plant will stand (location, air conditioning, light, winter
     * heating), so all of it is passed through to Rust instead of recomputing
     * anything here.
     */
    suspend fun catalogEntry(key: String): JSONObject? {
        val catalog = repo.speciesCatalog(
            country, month, location, airConditioned, light, heatedInWinter
        )
        for (i in 0 until catalog.length()) {
            val entry = catalog.getJSONObject(i)
            if (entry.optString("key") == key) return entry
        }
        return null
    }

    fun climateLine(entry: JSONObject): String {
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
        return context.getString(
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
    }

    fun applySpecies(item: JSONObject) {
        val key = item.optString("key")
        selectedKey = key
        speciesQuery = item.optString("display_name")
        suggestions = emptyList()
        scope.launch {
            try {
                val entry = catalogEntry(key) ?: return@launch
                // Das Feld ist das stabile BASISINTERVALL; Land+Monat
                // werden jeden Monat automatisch neu berechnet.
                interval = entry.optInt("watering_interval_days").toString()
                amount = entry.optInt("amount_ml").toString()
                val fert = entry.optInt("fertilizer_interval_days", 0)
                fertilizer = if (fert > 0) fert.toString() else ""
                // The species proposal also fills the light field (overridable).
                entry.optString("light").takeIf { it.isNotBlank() }?.let { light = it }
                careNotes = entry.optString("care_notes")
                climateInfo = climateLine(entry)
                val toxicity = entry.optString("toxicity")
                toxicityWarning = toxicity == "toxic" || toxicity == "mildly_toxic"
                val toxicityLabel = entry.optString("toxicity_label")
                val toxicityNote = entry.optString("toxicity_note")
                toxicityText = if (toxicityNote.isBlank()) {
                    toxicityLabel
                } else {
                    "$toxicityLabel: $toxicityNote"
                }
            } catch (e: Exception) {
                error = context.getString(R.string.error_catalog, e.message ?: "")
            }
        }
    }

    // Changing the location, light, heating or A/C state changes the
    // recommendation, but must not overwrite intervals typed by hand.
    LaunchedEffect(selectedKey, location, airConditioned, light, heatedInWinter) {
        val key = selectedKey ?: return@LaunchedEffect
        try {
            catalogEntry(key)?.let { climateInfo = climateLine(it) }
        } catch (_: Exception) {
            // The preview is optional; saving reports real errors.
        }
    }

    LaunchedEffect(selectedKey, amount, potDiameter, potHeight, potMaterial, drainage, substrate) {
        try {
            wateringAdvice = repo.wateringAdvice(
                species = selectedKey,
                amountMl = amount.toUIntOrNull() ?: 0u,
                potDiameterCm = potDiameter.toUIntOrNull(),
                potHeightCm = potHeight.toUIntOrNull(),
                potMaterial = potMaterial,
                drainage = drainage,
                substrate = substrate,
            )
        } catch (_: Exception) {
            wateringAdvice = null
        }
    }

    // Back / outside tap must not silently throw away a partly filled form.
    fun hasInput(): Boolean =
        name.isNotBlank() ||
            room.isNotBlank() ||
            location != "indoor" ||
            airConditioned ||
            light != "indirect" ||
            heatedInWinter ||
            speciesQuery.isNotBlank() ||
            interval.isNotBlank() ||
            amount.isNotBlank() ||
            fertilizer.isNotBlank() ||
            careNotes.isNotBlank() ||
            potDiameter.isNotBlank() ||
            potHeight.isNotBlank() ||
            potMaterial != null ||
            drainage != null ||
            substrate != null ||
            locationDetail.isNotBlank() ||
            barcode.isNotBlank() ||
            price.isNotBlank() ||
            acquiredOn != null ||
            tags.isNotBlank() ||
            notes.isNotBlank() ||
            photoPath != null ||
            lastWateredAt != null ||
            lastFertilizedAt != null

    fun requestDismiss() {
        if (hasInput()) confirmDiscard = true else onDismiss()
    }

    fun chooseLocation(value: String) {
        location = value
        if (value == "outdoor_year_round") {
            // Year-round outdoor plants are neither air-conditioned nor heated.
            airConditioned = false
            heatedInWinter = false
        } else if (value == "outdoor_seasonal") {
            airConditioned = false
        }
    }

    AlertDialog(
        onDismissRequest = ::requestDismiss,
        modifier = Modifier.fillMaxWidth(0.96f),
        properties = DialogProperties(usePlatformDefaultWidth = false),
        title = { Text(stringResource(R.string.dialog_add_title)) },
        text = {
            // Bounded height keeps Save/Cancel visible on small screens: the
            // form scrolls inside this box instead of pushing buttons off.
            val maxTextHeight = (LocalConfiguration.current.screenHeightDp * 0.58f).dp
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
                    value = speciesQuery,
                    onValueChange = {
                        speciesQuery = it
                        selectedKey = null
                        toxicityText = ""
                        toxicityWarning = false
                    },
                    label = { Text(labelSpecies) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                suggestions.take(5).forEach { item ->
                    val itemToxic = item.optString("toxicity") == "toxic" ||
                        item.optString("toxicity") == "mildly_toxic"
                    val base = context.getString(
                        R.string.suggestion_item,
                        item.optString("display_name"),
                        item.optString("botanical_name"),
                    )
                    val label = if (itemToxic) {
                        " ⚠ " + item.optString("toxicity_label")
                    } else {
                        ""
                    }
                    Text(
                        base + label,
                        style = MaterialTheme.typography.bodyMedium,
                        color = if (itemToxic) {
                            MaterialTheme.colorScheme.error
                        } else {
                            MaterialTheme.colorScheme.onSurface
                        },
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable { applySpecies(item) }
                            .padding(vertical = 6.dp, horizontal = 8.dp),
                    )
                }
                if (toxicityText.isNotBlank()) {
                    Text(
                        toxicityText,
                        style = MaterialTheme.typography.bodySmall,
                        color = if (toxicityWarning) {
                            MaterialTheme.colorScheme.error
                        } else {
                            MaterialTheme.colorScheme.onSurfaceVariant
                        },
                        modifier = Modifier.padding(vertical = 4.dp),
                    )
                }
                OutlinedTextField(
                    value = room,
                    onValueChange = { room = it },
                    label = { Text(labelRoom) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                val roomSuggestions = rooms.filter { suggestion ->
                    suggestion.isNotBlank() &&
                        !suggestion.equals(room.trim(), ignoreCase = true) &&
                        (room.isBlank() || suggestion.contains(room.trim(), ignoreCase = true))
                }
                if (roomSuggestions.isNotEmpty()) {
                    Row(
                        Modifier
                            .fillMaxWidth()
                            .horizontalScroll(rememberScrollState())
                            .padding(vertical = 4.dp),
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        roomSuggestions.forEach { suggestion ->
                            FilterChip(
                                selected = false,
                                onClick = { room = suggestion },
                                label = { Text(suggestion) },
                            )
                        }
                    }
                }

                // --- Where does the plant stand? --------------------------
                // Indoor rooms stay ~19-26 °C regardless of the country;
                // outdoor plants get the country's real seasonal swing, and a
                // plant that is only outside for the season is treated as
                // indoor in winter. Air conditioning is a per-room property.
                Text(
                    labelLocation,
                    style = MaterialTheme.typography.labelLarge,
                    modifier = Modifier.padding(top = 10.dp),
                )
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    listOf(
                        "indoor" to locationIndoor,
                        "outdoor_seasonal" to locationSeasonal,
                        "outdoor_year_round" to locationYearRound,
                    ).forEach { (value, label) ->
                        if (location == value) {
                            Button(
                                onClick = { chooseLocation(value) },
                                modifier = Modifier
                                    .weight(1f)
                                    .padding(horizontal = 1.dp),
                            ) { Text(label, style = MaterialTheme.typography.labelSmall) }
                        } else {
                            TextButton(
                                onClick = { chooseLocation(value) },
                                modifier = Modifier.weight(1f),
                            ) { Text(label, style = MaterialTheme.typography.labelSmall) }
                        }
                    }
                }
                Text(
                    locationHint,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                if (location == "indoor") {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Checkbox(
                            checked = airConditioned,
                            onCheckedChange = { airConditioned = it },
                        )
                        Column(Modifier.weight(1f)) {
                            Text(stringResource(R.string.settings_air_conditioned))
                            Text(
                                stringResource(R.string.settings_air_conditioned_hint),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                } else if (location == "outdoor_year_round") {
                    Text(
                        stringResource(R.string.plant_year_round_hint),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }

                // --- Light: care info indoors, a watering factor outdoors ----
                Text(
                    labelLight,
                    style = MaterialTheme.typography.labelLarge,
                    modifier = Modifier.padding(top = 10.dp),
                )
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    listOf(
                        "low" to lightLow,
                        "indirect" to lightIndirect,
                        "bright" to lightBright,
                        "direct" to lightDirect,
                    ).forEach { (value, label) ->
                        if (light == value) {
                            Button(
                                onClick = { light = value },
                                modifier = Modifier
                                    .weight(1f)
                                    .padding(horizontal = 1.dp),
                            ) { Text(label, style = MaterialTheme.typography.labelSmall) }
                        } else {
                            TextButton(
                                onClick = { light = value },
                                modifier = Modifier.weight(1f),
                            ) { Text(label, style = MaterialTheme.typography.labelSmall) }
                        }
                    }
                }
                Text(
                    lightHint,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                TextButton(onClick = { showLightMeter = true }) {
                    Text(stringResource(R.string.action_light_meter))
                }

                // --- Winter heating: indoor rooms and seasonal plants ---------
                if (location != "outdoor_year_round") {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Checkbox(
                            checked = heatedInWinter,
                            onCheckedChange = { heatedInWinter = it },
                        )
                        Column(Modifier.weight(1f)) {
                            Text(labelHeated)
                            Text(
                                heatedHint,
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                }
                if (climateInfo.isNotEmpty()) {
                    Text(
                        climateInfo,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(vertical = 6.dp),
                    )
                }
                PotAndSubstrateFields(
                    potDiameter = potDiameter,
                    onPotDiameterChange = { potDiameter = it },
                    potHeight = potHeight,
                    onPotHeightChange = { potHeight = it },
                    potMaterial = potMaterial,
                    onPotMaterialChange = { potMaterial = it },
                    drainage = drainage,
                    onDrainageChange = { drainage = it },
                    substrate = substrate,
                    onSubstrateChange = { substrate = it },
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
                    label = { Text(labelAmount) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                WateringAdvicePreview(
                    advice = wateringAdvice,
                    onApplyAmount = wateringAdvice?.optInt("recommended_ml")
                        ?.takeIf { it > 0 }
                        ?.let { recommended ->
                            { amount = recommended.toString() }
                        },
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
                    minLines = 3,
                )
                if (extraFieldsEnabled) {
                    PlantExtraFields(
                        locationDetail = locationDetail,
                        onLocationDetailChange = { locationDetail = it },
                        barcode = barcode,
                        onBarcodeChange = { barcode = it },
                        price = price,
                        onPriceChange = { price = it },
                        acquiredOn = acquiredOn,
                        onAcquiredOnChange = { acquiredOn = it },
                        tags = tags,
                        onTagsChange = { tags = it },
                        notes = notes,
                        onNotesChange = { notes = it },
                    )
                }

                // --- Last watering: seeds the initial append-only event -----
                Text(
                    labelLastWatered,
                    style = MaterialTheme.typography.labelLarge,
                    modifier = Modifier.padding(top = 10.dp),
                )
                Text(
                    hintLastWatered,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                TextButton(onClick = { showDatePicker { lastWateredAt = it } }) {
                    Text(lastWateredAt ?: actionPickDate)
                }

                // --- Last fertilization: seeds a separate append-only event
                Text(
                    labelLastFertilized,
                    style = MaterialTheme.typography.labelLarge,
                    modifier = Modifier.padding(top = 10.dp),
                )
                Text(
                    hintLastFertilized,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                TextButton(onClick = { showDatePicker { lastFertilizedAt = it } }) {
                    Text(lastFertilizedAt ?: actionPickDate)
                }

                // --- Photo: explicit camera / gallery choice ---------------
                Text(
                    photoSourceTitle,
                    style = MaterialTheme.typography.labelLarge,
                    modifier = Modifier.padding(top = 10.dp),
                )
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Button(onClick = ::launchCamera, modifier = Modifier.weight(1f)) {
                        Text(actionCamera)
                    }
                    Button(onClick = ::launchGallery, modifier = Modifier.weight(1f)) {
                        Text(actionGallery)
                    }
                }
                if (photoPath != null) {
                    Text(
                        context.getString(R.string.photo_saved, File(photoPath!!).name),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    PlantPhotoCropPreview(
                        path = photoPath,
                        focusX = focusX,
                        focusY = focusY,
                        onFocusChange = { x, y ->
                            focusX = x
                            focusY = y
                        },
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 6.dp)
                            .height(110.dp)
                            .clip(RoundedCornerShape(12.dp)),
                    )
                    Text(
                        stringResource(R.string.crop_hint),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(top = 2.dp),
                    )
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
            Button(onClick = {
                if (name.isBlank()) {
                    error = nameRequired
                    return@Button
                }
                val parsedPrice = if (extraFieldsEnabled && price.isNotBlank()) {
                    parsePriceInput(price)
                } else {
                    null
                }
                if (extraFieldsEnabled && price.isNotBlank() && parsedPrice == null) {
                    error = context.getString(R.string.price_invalid)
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
                            lastWateredAt = lastWateredAt,
                            lastFertilizedAt = lastFertilizedAt,
                            location = location,
                            airConditioned = airConditioned,
                            light = light,
                            heatedInWinter = heatedInWinter,
                            photoFocusX = focusX.toDouble(),
                            photoFocusY = focusY.toDouble(),
                            potSizeCm = potDiameter.toUIntOrNull(),
                            potHeightCm = potHeight.toUIntOrNull(),
                            potMaterial = potMaterial,
                            drainage = drainage,
                            substrate = substrate,
                            locationDetail = if (extraFieldsEnabled) locationDetail else null,
                            barcode = if (extraFieldsEnabled) barcode else null,
                            price = parsedPrice,
                            acquiredOn = if (extraFieldsEnabled) acquiredOn else null,
                            tags = if (extraFieldsEnabled) tags else null,
                            notes = if (extraFieldsEnabled) notes else null,
                        )
                        // Missing dates default to "now" in Rust, so a new
                        // plant starts its cycles instead of being overdue.
                        onSaved()
                    } catch (e: Exception) {
                        error = context.getString(R.string.error_save, e.message ?: "")
                    }
                }
            }) { Text(stringResource(R.string.action_save)) }
        },
        dismissButton = {
            TextButton(onClick = ::requestDismiss) { Text(stringResource(R.string.action_cancel)) }
        },
    )

    if (confirmDiscard) {
        AlertDialog(
            onDismissRequest = { confirmDiscard = false },
            title = { Text(stringResource(R.string.confirm_discard_title)) },
            text = { Text(stringResource(R.string.confirm_discard_message)) },
            confirmButton = {
                TextButton(onClick = {
                    confirmDiscard = false
                    // Remove the compressed copy that was created for this
                    // never-saved plant, otherwise it stays orphaned.
                    photoPath?.let { path -> runCatching { File(path).delete() } }
                    onDismiss()
                }) { Text(stringResource(R.string.action_discard)) }
            },
            dismissButton = {
                TextButton(onClick = { confirmDiscard = false }) {
                    Text(stringResource(R.string.action_continue))
                }
            },
        )
    }

    if (showLightMeter) {
        LightMeterDialog(
            requiredLight = light,
            displayName = name.takeIf { it.isNotBlank() },
            onApply = { measured -> light = measured },
            onDismiss = { showLightMeter = false },
        )
    }
}
