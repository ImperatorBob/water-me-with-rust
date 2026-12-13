package de.waterme

import android.content.Context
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
import androidx.compose.ui.unit.dp
import androidx.core.content.FileProvider
import kotlinx.coroutines.launch
import org.json.JSONObject
import java.io.File

/**
 * Add-a-plant form. Species autocomplete comes from the researched catalogue,
 * all values are pre-filled but editable, and the photo is taken *here*
 * (not afterwards, unlike the original app).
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
            error = "Vorschläge: ${e.message}"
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
                    climateInfo = "$country · Monat $month · ${entry.optString("season")} " +
                        "· aktuell ${entry.optInt("recommended_interval_days")} Tage " +
                        "· ${entry.optString("water_quality")} Wasser\n" +
                        "Saisonprofil: Frühling ${entry.optInt("spring_days")} · " +
                        "Sommer ${entry.optInt("summer_days")} · " +
                        "Herbst ${entry.optInt("autumn_days")} · " +
                        "Winter ${entry.optInt("winter_days")} Tage"
                    break
                }
            } catch (e: Exception) {
                error = "Katalog: ${e.message}"
            }
        }
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("Pflanze hinzufügen") },
        text = {
            Column(
                Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
            ) {
                OutlinedTextField(
                    value = name,
                    onValueChange = { name = it },
                    label = { Text("Name") },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                OutlinedTextField(
                    value = speciesQuery,
                    onValueChange = {
                        speciesQuery = it
                        selectedKey = null
                    },
                    label = { Text("Art (Vorschläge)") },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                suggestions.take(5).forEach { item ->
                    Text(
                        "• ${item.optString("display_name")} (${item.optString("botanical_name")})",
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable { applySpecies(item) }
                            .padding(vertical = 4.dp, horizontal = 8.dp),
                    )
                }
                OutlinedTextField(
                    value = room,
                    onValueChange = { room = it },
                    label = { Text("Zimmer") },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                if (climateInfo.isNotEmpty()) {
                    Text(climateInfo, Modifier.padding(vertical = 4.dp))
                }
                OutlinedTextField(
                    value = interval,
                    onValueChange = { interval = it },
                    label = { Text("Gießintervall Basis (Tage) — Klima passt es an") },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                OutlinedTextField(
                    value = amount,
                    onValueChange = { amount = it },
                    label = { Text("Wassermenge (ml)") },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                OutlinedTextField(
                    value = fertilizer,
                    onValueChange = { fertilizer = it },
                    label = { Text("Düngeintervall (Tage, optional)") },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                )
                OutlinedTextField(
                    value = careNotes,
                    onValueChange = { careNotes = it },
                    label = { Text("Pflegehinweise") },
                    modifier = Modifier.fillMaxWidth(),
                )
                TextButton(onClick = ::launchCamera) {
                    Text(if (photoPath == null) "📷 Foto aufnehmen" else "📷 Foto erneut aufnehmen")
                }
                if (photoPath != null) {
                    Text("Foto: $photoPath")
                }
                if (error.isNotEmpty()) {
                    Text(error, Modifier.padding(top = 4.dp))
                }
            }
        },
        confirmButton = {
            Button(onClick = {
                if (name.isBlank()) {
                    error = "Bitte einen Namen eingeben."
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
                        error = "Speichern: ${e.message}"
                    }
                }
            }) { Text("Speichern") }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) { Text("Abbrechen") }
        },
    )
}

/** ISO 3166-1 alpha-2 from the device locale — no location permission needed. */
fun deviceCountry(context: Context): String =
    context.resources.configuration.locales[0].country.ifBlank { "DE" }

/** 1-12 from the system clock. */
fun currentMonth(): Int = java.util.Calendar.getInstance()
    .get(java.util.Calendar.MONTH) + 1
