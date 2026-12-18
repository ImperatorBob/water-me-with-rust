package de.waterme

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.json.JSONObject

/**
 * Optional pot/substrate fields shared by the add and edit dialogs (#17).
 * All fields stay optional; old plants without data continue to work.
 */
@Composable
fun PotAndSubstrateFields(
    potDiameter: String,
    onPotDiameterChange: (String) -> Unit,
    potHeight: String,
    onPotHeightChange: (String) -> Unit,
    potMaterial: String?,
    onPotMaterialChange: (String?) -> Unit,
    drainage: Boolean?,
    onDrainageChange: (Boolean?) -> Unit,
    substrate: String?,
    onSubstrateChange: (String?) -> Unit,
) {
    Text(
        stringResource(R.string.hint_pot_optional),
        style = MaterialTheme.typography.bodySmall,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.padding(top = 10.dp),
    )
    Row(
        Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        OutlinedTextField(
            value = potDiameter,
            onValueChange = onPotDiameterChange,
            label = { Text(stringResource(R.string.label_pot_diameter)) },
            modifier = Modifier.weight(1f),
            singleLine = true,
        )
        OutlinedTextField(
            value = potHeight,
            onValueChange = onPotHeightChange,
            label = { Text(stringResource(R.string.label_pot_height)) },
            modifier = Modifier.weight(1f),
            singleLine = true,
        )
    }
    Text(
        stringResource(R.string.label_pot_material),
        style = MaterialTheme.typography.labelLarge,
        modifier = Modifier.padding(top = 8.dp),
    )
    Row(
        Modifier
            .fillMaxWidth()
            .horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        FilterChip(
            selected = potMaterial == "terracotta",
            onClick = {
                onPotMaterialChange(if (potMaterial == "terracotta") null else "terracotta")
            },
            label = { Text(stringResource(R.string.pot_terracotta)) },
        )
        FilterChip(
            selected = potMaterial == "plastic",
            onClick = {
                onPotMaterialChange(if (potMaterial == "plastic") null else "plastic")
            },
            label = { Text(stringResource(R.string.pot_plastic)) },
        )
    }
    Text(
        stringResource(R.string.label_drainage),
        style = MaterialTheme.typography.labelLarge,
        modifier = Modifier.padding(top = 8.dp),
    )
    Row(
        Modifier
            .fillMaxWidth()
            .horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        FilterChip(
            selected = drainage == true,
            onClick = { onDrainageChange(true) },
            label = { Text(stringResource(R.string.drainage_yes)) },
        )
        FilterChip(
            selected = drainage == false,
            onClick = { onDrainageChange(false) },
            label = { Text(stringResource(R.string.drainage_no)) },
        )
    }
    Text(
        stringResource(R.string.label_substrate),
        style = MaterialTheme.typography.labelLarge,
        modifier = Modifier.padding(top = 8.dp),
    )
    Row(
        Modifier
            .fillMaxWidth()
            .horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        listOf(
            "peat_based" to stringResource(R.string.substrate_peat),
            "mineral" to stringResource(R.string.substrate_mineral),
            "cactus" to stringResource(R.string.substrate_cactus),
            "orchid_bark" to stringResource(R.string.substrate_orchid),
        ).forEach { (value, label) ->
            FilterChip(
                selected = substrate == value,
                onClick = { onSubstrateChange(if (substrate == value) null else value) },
                label = { Text(label) },
            )
        }
    }
}

/** Compact live recommendation preview shown in the add/edit dialogs. */
@Composable
fun WateringAdvicePreview(
    advice: JSONObject?,
    onApplyAmount: (() -> Unit)? = null,
) {
    if (advice == null) return
    val recommended = advice.optInt("recommended_ml")
    if (recommended <= 0) return
    val usesPotSize = advice.optBoolean("uses_pot_size", false)
    val risk = advice.optString("risk")
    Column(Modifier.padding(top = 6.dp)) {
        Text(
            stringResource(
                if (usesPotSize) R.string.watering_advice_amount
                else R.string.watering_advice_amount_base,
                recommended,
            ),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.primary,
        )
        Text(
            advice.optString("method_text"),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        Text(
            stringResource(
                R.string.watering_advice_risk,
                advice.optString("risk_label"),
            ),
            style = MaterialTheme.typography.bodySmall,
            color = if (risk == "high") {
                MaterialTheme.colorScheme.error
            } else {
                MaterialTheme.colorScheme.onSurfaceVariant
            },
        )
        if (onApplyAmount != null) {
            TextButton(onClick = onApplyAmount, modifier = Modifier.padding(top = 2.dp)) {
                Text(stringResource(R.string.action_apply_amount))
            }
        }
    }
}

/** Full recommendation block in the plant detail view. */
@Composable
fun WateringAdviceDetails(advice: JSONObject) {
    val recommended = advice.optInt("recommended_ml")
    if (recommended <= 0) return
    val usesPotSize = advice.optBoolean("uses_pot_size", false)
    val risk = advice.optString("risk")
    val hints = advice.optJSONArray("hints")
    Text(
        stringResource(R.string.watering_advice_title),
        style = MaterialTheme.typography.labelLarge,
        modifier = Modifier.padding(top = 12.dp),
    )
    Text(
        stringResource(
            if (usesPotSize) R.string.watering_advice_amount
            else R.string.watering_advice_amount_base,
            recommended,
        ),
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.primary,
    )
    Text(
        stringResource(R.string.watering_advice_method),
        style = MaterialTheme.typography.labelSmall,
        modifier = Modifier.padding(top = 6.dp),
    )
    Text(
        advice.optString("method_text"),
        style = MaterialTheme.typography.bodyMedium,
    )
    Text(
        stringResource(
            R.string.watering_advice_risk,
            advice.optString("risk_label"),
        ),
        style = MaterialTheme.typography.bodyMedium,
        color = if (risk == "high") {
            MaterialTheme.colorScheme.error
        } else {
            MaterialTheme.colorScheme.onSurface
        },
        modifier = Modifier.padding(top = 6.dp),
    )
    Text(
        advice.optString("risk_text"),
        style = MaterialTheme.typography.bodySmall,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
    if (hints != null) {
        for (index in 0 until hints.length()) {
            val hint = hints.optString(index)
            if (hint.isNotBlank()) {
                Text(
                    "• $hint",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(top = 2.dp),
                )
            }
        }
    }
    Text(
        advice.optString("disclaimer"),
        style = MaterialTheme.typography.bodySmall,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.padding(top = 6.dp),
    )
}
