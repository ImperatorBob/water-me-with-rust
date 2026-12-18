package de.waterme

import android.app.DatePickerDialog
import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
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
import androidx.compose.runtime.DisposableEffect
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

/** Edit or remove an existing plant. Every value stays overridable.
 * `lastDates` is the plant's entry from `plant_schedule()` (last watered /
 * fertilized dates) and may be null when the schedule is unavailable. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun EditPlantDialog(
    plant: JSONObject,
    repo: WaterMeRepository,
    lastDates: JSONObject? = null,
    rooms: List<String> = emptyList(),
    extraFieldsEnabled: Boolean = false,
    onDismiss: () -> Unit,
    onSaved: () -> Unit,
    onDataChanged: () -> Unit = {},
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var showCareTasks by remember { mutableStateOf(false) }
    // Use the UUID as needle: `find_plant` accepts it, and it stays stable
    // even when the user renames the plant in this dialog.
    val needle = plant.optString("id")
    val schedule = plant.optJSONObject("schedule")
    var showLightMeter by remember { mutableStateOf(false) }
    var potDiameter by remember {
        mutableStateOf(
            plant.optInt("pot_size_cm", 0).takeIf { it > 0 }?.toString() ?: ""
        )
    }
    var potHeight by remember {
        mutableStateOf(
            plant.optInt("pot_height_cm", 0).takeIf { it > 0 }?.toString() ?: ""
        )
    }
    var potMaterial by remember {
        mutableStateOf(
            if (plant.isNull("pot_material")) null
            else plant.optString("pot_material", "").takeIf { it.isNotBlank() }
        )
    }
    var drainage by remember {
        mutableStateOf(
            if (plant.has("drainage") && !plant.isNull("drainage")) {
                plant.optBoolean("drainage")
            } else {
                null
            }
        )
    }
    var substrate by remember {
        mutableStateOf(
            if (plant.isNull("substrate")) null
            else plant.optString("substrate", "").takeIf { it.isNotBlank() }
        )
    }
    var wateringAdvice by remember { mutableStateOf<JSONObject?>(null) }

    var name by remember { mutableStateOf(plant.optString("name", "")) }
    var room by remember { mutableStateOf(plant.optString("room", "")) }
    var location by remember { mutableStateOf(plant.optString("location", "indoor")) }
    var airConditioned by remember { mutableStateOf(plant.optBoolean("air_conditioned", false)) }
    var light by remember { mutableStateOf(plant.optString("light", "indirect")) }
    var heatedInWinter by remember {
        mutableStateOf(plant.optBoolean("heated_in_winter", false))
    }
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
    // Optional collection fields (#20); hidden rows keep their stored values
    // because only changed values are sent when the switch is on.
    var locationDetail by remember {
        mutableStateOf(plant.optString("location_detail", ""))
    }
    var barcode by remember {
        mutableStateOf(
            if (plant.has("barcode") && !plant.isNull("barcode")) {
                plant.optString("barcode", "")
            } else {
                ""
            }
        )
    }
    var price by remember {
        mutableStateOf(
            if (plant.has("price") && !plant.isNull("price")) {
                plant.optDouble("price", 0.0).takeIf { it > 0.0 }
                    ?.let(::formatPriceInput) ?: ""
            } else {
                ""
            }
        )
    }
    var acquiredOn by remember {
        mutableStateOf(
            if (plant.has("acquired_on") && !plant.isNull("acquired_on")) {
                plant.optString("acquired_on", "").takeIf { it.isNotBlank() }
            } else {
                null
            }
        )
    }
    var tags by remember { mutableStateOf(plantTagsText(plant)) }
    var notes by remember { mutableStateOf(plant.optString("notes", "")) }
    var showDeleteConfirm by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf("") }
    val originalPhoto = plant.optString("photo_path", "")
        .takeIf { it.isNotBlank() && File(it).isFile }
    var photoPath by remember { mutableStateOf(originalPhoto) }
    var photoChanged by remember { mutableStateOf(false) }
    var photoRemoved by remember { mutableStateOf(false) }
    var focusX by remember {
        mutableStateOf(plant.optDouble("photo_focus_x", 0.5).toFloat().coerceIn(0f, 1f))
    }
    var focusY by remember {
        mutableStateOf(plant.optDouble("photo_focus_y", 0.5).toFloat().coerceIn(0f, 1f))
    }
    var pendingPhotoPath by remember { mutableStateOf<String?>(null) }
    var saved by remember { mutableStateOf(false) }

    // A photo referenced by the diary may not be deleted from disk when the
    // profile photo changes; otherwise a diary entry would lose its image.
    fun diaryReferences(path: String?): Boolean {
        if (path.isNullOrBlank()) return false
        val photos = plant.optJSONArray("diary_photos") ?: return false
        for (index in 0 until photos.length()) {
            val photo = photos.optJSONObject(index) ?: continue
            if (!photo.isNull("path") && photo.optString("path", "") == path) return true
        }
        return false
    }

    // A photo picked in this dialog but never saved must not stay orphaned.
    DisposableEffect(Unit) {
        onDispose {
            val abandoned = photoPath
            if (!saved && abandoned != null && abandoned != originalPhoto) {
                runCatching { File(abandoned).delete() }
            }
        }
    }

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
                val savedPhoto = withContext(Dispatchers.IO) {
                    PhotoStore.saveFromFile(context, File(captured))
                }
                File(captured).delete()
                val previous = photoPath
                if (previous != null && previous != originalPhoto && !diaryReferences(previous)) {
                    runCatching { File(previous).delete() }
                }
                photoPath = savedPhoto.absolutePath
                photoChanged = true
                photoRemoved = false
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
                val savedPhoto = withContext(Dispatchers.IO) {
                    PhotoStore.saveFromUri(context, uri)
                }
                val previous = photoPath
                if (previous != null && previous != originalPhoto && !diaryReferences(previous)) {
                    runCatching { File(previous).delete() }
                }
                photoPath = savedPhoto.absolutePath
                photoChanged = true
                photoRemoved = false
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

    fun removePhoto() {
        val previous = photoPath
        if (previous != null && previous != originalPhoto && !diaryReferences(previous)) {
            runCatching { File(previous).delete() }
        }
        photoPath = null
        photoChanged = false
        photoRemoved = originalPhoto != null
        focusX = 0.5f
        focusY = 0.5f
    }

    // "Last watered" / "last fertilized" are corrected by adding append-only
    // events. The due date and the current cycle then follow automatically.
    // Live watering recommendation (#17) from the current draft fields.
    LaunchedEffect(
        amount,
        potDiameter,
        potHeight,
        potMaterial,
        drainage,
        substrate,
    ) {
        try {
            val speciesKey = plant.optString("species_key", "").takeIf { it.isNotBlank() }
            wateringAdvice = repo.wateringAdvice(
                species = speciesKey,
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

    fun dateOf(key: String): String? {
        val value = lastDates?.opt(key) ?: return null
        return (value as? String)?.takeIf { it.length >= 10 }?.substring(0, 10)
    }
    var lastWateredAt by remember { mutableStateOf(dateOf("last_watered_at")) }
    var lastFertilizedAt by remember { mutableStateOf(dateOf("last_fertilized_at")) }

    val labelInterval = stringResource(R.string.label_interval_base)
    val hintInterval = stringResource(R.string.hint_interval_base)
    val deleteConfirm = stringResource(R.string.delete_confirm)
    val nameRequired = stringResource(R.string.error_name_required)
    val labelLastWatered = stringResource(R.string.label_last_watered)
    val hintLastWatered = stringResource(R.string.hint_last_watered)
    val labelLastFertilized = stringResource(R.string.label_last_fertilized)
    val hintLastFertilized = stringResource(R.string.hint_last_fertilized)
    val actionPickDate = stringResource(R.string.action_pick_date)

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

    fun save() {
        val parsedPrice = if (extraFieldsEnabled && price.isNotBlank()) {
            parsePriceInput(price)
        } else {
            null
        }
        if (extraFieldsEnabled && price.isNotBlank() && parsedPrice == null) {
            error = context.getString(R.string.price_invalid)
            return
        }
        scope.launch {
            try {
                val originalWatered = dateOf("last_watered_at")
                val originalFed = dateOf("last_fertilized_at")
                val sendPhotoPath = when {
                    photoRemoved -> ""
                    photoChanged -> photoPath
                    else -> null
                }
                repo.updatePlant(
                    needle = needle,
                    name = name.trim(),
                    room = room,
                    intervalDays = interval.toUIntOrNull(),
                    amountMl = amount.toUIntOrNull(),
                    // Empty or 0 clears the fertilizing interval.
                    fertilizerDays = fertilizer.toUIntOrNull() ?: 0u,
                    photoPath = sendPhotoPath,
                    careNotes = careNotes,
                    location = location,
                    airConditioned = airConditioned,
                    light = light,
                    heatedInWinter = heatedInWinter,
                    photoFocusX = focusX.toDouble(),
                    photoFocusY = focusY.toDouble(),
                    potSizeCm = if (potDiameter.isBlank()) 0u else potDiameter.toUIntOrNull(),
                    potHeightCm = if (potHeight.isBlank()) 0u else potHeight.toUIntOrNull(),
                    potMaterial = potMaterial ?: "",
                    drainage = drainage,
                    substrate = substrate ?: "",
                    locationDetail = if (extraFieldsEnabled) locationDetail else null,
                    barcode = if (extraFieldsEnabled) barcode else null,
                    price = if (extraFieldsEnabled) (parsedPrice ?: 0.0) else null,
                    acquiredOn = if (extraFieldsEnabled) (acquiredOn ?: "") else null,
                    tags = if (extraFieldsEnabled) tags else null,
                    notes = if (extraFieldsEnabled) notes else null,
                )
                saved = true
                if ((photoChanged || photoRemoved) && originalPhoto != null &&
                    !diaryReferences(originalPhoto)
                ) {
                    runCatching { File(originalPhoto).delete() }
                }
                if (lastWateredAt != null && lastWateredAt != originalWatered) {
                    repo.recordWateringAt(needle, lastWateredAt!!)
                }
                if (lastFertilizedAt != null && lastFertilizedAt != originalFed) {
                    repo.seedFertilization(needle, lastFertilizedAt!!)
                }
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
                Text(
                    stringResource(R.string.photo_source_title),
                    style = MaterialTheme.typography.labelLarge,
                    modifier = Modifier.padding(bottom = 4.dp),
                )
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Button(onClick = ::launchCamera, modifier = Modifier.weight(1f)) {
                        Text(stringResource(R.string.action_camera))
                    }
                    Button(onClick = ::launchGallery, modifier = Modifier.weight(1f)) {
                        Text(stringResource(R.string.action_gallery))
                    }
                }
                photoPath?.let { path ->
                    Text(
                        context.getString(R.string.photo_saved, File(path).name),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(top = 6.dp),
                    )
                    PlantPhotoCropPreview(
                        path = path,
                        focusX = focusX,
                        focusY = focusY,
                        onFocusChange = { x, y ->
                            focusX = x
                            focusY = y
                        },
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 4.dp)
                            .height(110.dp)
                            .clip(RoundedCornerShape(12.dp)),
                    )
                    Text(
                        stringResource(R.string.crop_hint),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(top = 2.dp),
                    )
                    TextButton(onClick = ::removePhoto) {
                        Text(
                            stringResource(R.string.action_remove_photo),
                            color = MaterialTheme.colorScheme.error,
                        )
                    }
                }
                OutlinedTextField(
                    value = name,
                    onValueChange = { name = it },
                    label = { Text(stringResource(R.string.label_name)) },
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(top = 10.dp),
                    singleLine = true,
                )
                OutlinedTextField(
                    value = room,
                    onValueChange = { room = it },
                    label = { Text(stringResource(R.string.label_room)) },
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

                // --- Location + room air conditioning ----------------------
                Text(
                    stringResource(R.string.label_location),
                    style = MaterialTheme.typography.labelLarge,
                    modifier = Modifier.padding(top = 10.dp),
                )
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    listOf(
                        "indoor" to stringResource(R.string.location_indoor),
                        "outdoor_seasonal" to stringResource(R.string.location_seasonal),
                        "outdoor_year_round" to stringResource(R.string.location_year_round),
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
                    stringResource(R.string.location_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                if (location == "indoor") {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Checkbox(
                            checked = airConditioned,
                            onCheckedChange = { airConditioned = it },
                        )
                        Text(
                            stringResource(R.string.settings_air_conditioned),
                            style = MaterialTheme.typography.bodyMedium,
                            modifier = Modifier.weight(1f),
                        )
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
                    stringResource(R.string.label_light),
                    style = MaterialTheme.typography.labelLarge,
                    modifier = Modifier.padding(top = 10.dp),
                )
                Row(
                    Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    listOf(
                        "low" to stringResource(R.string.light_low),
                        "indirect" to stringResource(R.string.light_indirect),
                        "bright" to stringResource(R.string.light_bright),
                        "direct" to stringResource(R.string.light_direct),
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
                    stringResource(R.string.light_hint),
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
                            Text(
                                stringResource(R.string.label_heated_in_winter),
                                style = MaterialTheme.typography.bodyMedium,
                            )
                            Text(
                                stringResource(R.string.heated_hint),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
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
                    label = { Text(stringResource(R.string.label_amount_ml)) },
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
                    label = { Text(stringResource(R.string.label_fertilizer_days)) },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                TextButton(
                    onClick = { showCareTasks = true },
                    modifier = Modifier.padding(top = 2.dp),
                ) { Text(stringResource(R.string.special_care_manage_tasks)) }
                OutlinedTextField(
                    value = careNotes,
                    onValueChange = { careNotes = it },
                    label = { Text(stringResource(R.string.label_care_notes)) },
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

                // --- Last watering / fertilizing: new append-only events ----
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
                Text(
                    labelLastFertilized,
                    style = MaterialTheme.typography.labelLarge,
                    modifier = Modifier.padding(top = 6.dp),
                )
                Text(
                    hintLastFertilized,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                TextButton(onClick = { showDatePicker { lastFertilizedAt = it } }) {
                    Text(lastFertilizedAt ?: actionPickDate)
                }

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

    if (showCareTasks) {
        SpecialCareTasksDialog(
            repo = repo,
            needle = needle,
            plantName = name.ifBlank { plant.optString("name") },
            onDismiss = { showCareTasks = false },
            onChanged = onDataChanged,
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
