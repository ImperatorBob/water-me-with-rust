package de.waterme

import android.app.DatePickerDialog
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.json.JSONObject
import java.text.NumberFormat
import java.util.Locale
import java.util.UUID
import kotlin.random.Random

/** Parse a typed price accepting both comma and dot as decimal separator. */
fun parsePriceInput(value: String): Double? {
    val normalized = value.trim().replace(',', '.')
    if (normalized.isEmpty()) return null
    val parsed = normalized.toDoubleOrNull() ?: return null
    return parsed.takeIf { it.isFinite() && it >= 0.0 }
}

/** Plain decimal input for the edit field (dot separator, two decimals). */
fun formatPriceInput(value: Double): String =
    String.format(Locale.US, "%.2f", value)

/** Localized currency display for detail and statistics. */
fun formatPriceValue(context: android.content.Context, value: Double): String {
    val locale = context.resources.configuration.locales[0]
    return NumberFormat.getCurrencyInstance(locale).format(value)
}

/** Generate a compact inventory barcode when the user does not have one. */
fun generateBarcodeValue(): String {
    val suffix = UUID.randomUUID().toString().replace("-", "").take(8).uppercase(Locale.US)
    return "WM-$suffix-${Random.nextInt(1000, 9999)}"
}

fun plantTagsText(plant: JSONObject): String {
    val array = plant.optJSONArray("tags") ?: return ""
    val tags = ArrayList<String>()
    for (index in 0 until array.length()) {
        val tag = array.optString(index).trim()
        if (tag.isNotEmpty()) tags.add(tag)
    }
    return tags.joinToString(", ")
}

/**
 * Optional collection fields (#20), shown in add/edit only when the
 * device-local extra-fields switch is on.
 */
@Composable
fun PlantExtraFields(
    locationDetail: String,
    onLocationDetailChange: (String) -> Unit,
    barcode: String,
    onBarcodeChange: (String) -> Unit,
    price: String,
    onPriceChange: (String) -> Unit,
    acquiredOn: String?,
    onAcquiredOnChange: (String?) -> Unit,
    tags: String,
    onTagsChange: (String) -> Unit,
    notes: String,
    onNotesChange: (String) -> Unit,
) {
    val context = LocalContext.current

    fun showAcquiredPicker() {
        val initial = acquiredOn?.let { runCatching { java.time.LocalDate.parse(it) }.getOrNull() }
            ?: java.time.LocalDate.now()
        val picker = DatePickerDialog(
            context,
            { _, year, month, day ->
                onAcquiredOnChange(
                    "%04d-%02d-%02d".format(year, month + 1, day)
                )
            },
            initial.year,
            initial.monthValue - 1,
            initial.dayOfMonth,
        )
        picker.datePicker.maxDate = System.currentTimeMillis()
        picker.show()
    }

    Column(Modifier.fillMaxWidth().padding(top = 10.dp)) {
        Text(
            stringResource(R.string.settings_extra_fields_title),
            style = MaterialTheme.typography.titleSmall,
            color = MaterialTheme.colorScheme.primary,
        )
        OutlinedTextField(
            value = locationDetail,
            onValueChange = onLocationDetailChange,
            label = { Text(stringResource(R.string.label_location_detail)) },
            modifier = Modifier.fillMaxWidth(),
            singleLine = true,
        )
        Row(
            Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            OutlinedTextField(
                value = barcode,
                onValueChange = onBarcodeChange,
                label = { Text(stringResource(R.string.label_barcode)) },
                modifier = Modifier.weight(1f),
                singleLine = true,
            )
            TextButton(onClick = { onBarcodeChange(generateBarcodeValue()) }) {
                Text(stringResource(R.string.action_generate_barcode))
            }
        }
        OutlinedTextField(
            value = price,
            onValueChange = onPriceChange,
            label = { Text(stringResource(R.string.label_price)) },
            modifier = Modifier.fillMaxWidth(),
            singleLine = true,
        )
        Text(
            stringResource(R.string.label_acquired_on),
            style = MaterialTheme.typography.labelLarge,
            modifier = Modifier.padding(top = 6.dp),
        )
        Row(
            Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            TextButton(onClick = ::showAcquiredPicker) {
                Text(
                    acquiredOn?.let { formatDateValue(context, it) ?: it }
                        ?: stringResource(R.string.action_pick_date)
                )
            }
            if (!acquiredOn.isNullOrBlank()) {
                TextButton(onClick = { onAcquiredOnChange(null) }) {
                    Text(stringResource(R.string.action_clear_date))
                }
            }
        }
        OutlinedTextField(
            value = tags,
            onValueChange = onTagsChange,
            label = { Text(stringResource(R.string.label_tags)) },
            modifier = Modifier.fillMaxWidth(),
            singleLine = true,
        )
        OutlinedTextField(
            value = notes,
            onValueChange = onNotesChange,
            label = { Text(stringResource(R.string.label_notes)) },
            modifier = Modifier.fillMaxWidth(),
            minLines = 2,
        )
    }
}

/** Read-only display of the optional collection fields in the detail dialog. */
@Composable
fun PlantExtraFieldsDetails(plant: JSONObject) {
    val context = LocalContext.current
    val locationDetail = plant.optString("location_detail", "").trim()
    val barcode = if (plant.has("barcode") && !plant.isNull("barcode")) {
        plant.optString("barcode", "").trim()
    } else {
        ""
    }
    val price = if (plant.has("price") && !plant.isNull("price")) {
        plant.optDouble("price", 0.0).takeIf { it > 0.0 }
    } else {
        null
    }
    val acquired = if (plant.has("acquired_on") && !plant.isNull("acquired_on")) {
        plant.optString("acquired_on", "").takeIf { it.isNotBlank() }
    } else {
        null
    }
    val tags = plantTagsText(plant)
    val notes = plant.optString("notes", "").trim()
    if (locationDetail.isEmpty() && barcode.isEmpty() && price == null &&
        acquired == null && tags.isEmpty() && notes.isEmpty()
    ) {
        return
    }
    Text(
        stringResource(R.string.settings_extra_fields_title),
        style = MaterialTheme.typography.labelLarge,
        modifier = Modifier.padding(top = 12.dp),
    )
    if (locationDetail.isNotEmpty()) {
        Text(
            "${stringResource(R.string.label_location_detail)}: $locationDetail",
            style = MaterialTheme.typography.bodyMedium,
        )
    }
    if (barcode.isNotEmpty()) {
        Text(
            "${stringResource(R.string.label_barcode)}: $barcode",
            style = MaterialTheme.typography.bodyMedium,
        )
    }
    if (price != null) {
        Text(
            "${stringResource(R.string.label_price)}: ${formatPriceValue(context, price)}",
            style = MaterialTheme.typography.bodyMedium,
        )
    }
    if (acquired != null) {
        Text(
            "${stringResource(R.string.label_acquired_on)}: " +
                (formatDateValue(context, acquired) ?: acquired),
            style = MaterialTheme.typography.bodyMedium,
        )
    }
    if (tags.isNotEmpty()) {
        Text(
            "${stringResource(R.string.label_tags)}: $tags",
            style = MaterialTheme.typography.bodyMedium,
        )
    }
    if (notes.isNotEmpty()) {
        Text(
            "${stringResource(R.string.label_notes)}: $notes",
            style = MaterialTheme.typography.bodyMedium,
            modifier = Modifier.padding(top = 2.dp),
        )
    }
}
