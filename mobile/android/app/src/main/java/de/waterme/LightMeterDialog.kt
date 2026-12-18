package de.waterme

import android.content.Context
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.os.SystemClock
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt

/** Coarse light bands for the meter; thresholds are orientation only. */
enum class LightBand(val key: String) {
    Low("low"),
    Indirect("indirect"),
    Bright("bright"),
    Direct("direct"),
}

enum class LightMatch { Fits, TooDark, TooBright }

data class PlantLightNeed(val name: String, val light: String)

/**
 * Rough lux-to-band mapping (not a calibrated measurement):
 * < 250 lx shady, 250-1500 lx indirect, 1500-10000 lx bright,
 * >= 10000 lx direct sun. Phones measure at the sensor, not at leaf level.
 */
fun lightBandForLux(lux: Float): LightBand = when {
    lux < 250f -> LightBand.Low
    lux < 1500f -> LightBand.Indirect
    lux < 10_000f -> LightBand.Bright
    else -> LightBand.Direct
}

fun parseLightBand(value: String): LightBand = when (value.trim().lowercase()) {
    "low", "schatten", "schattig" -> LightBand.Low
    "bright", "hell", "halbschatten" -> LightBand.Bright
    "direct", "sonne", "volle sonne", "direkte sonne" -> LightBand.Direct
    else -> LightBand.Indirect
}

fun matchLight(required: String, measured: LightBand): LightMatch {
    val need = parseLightBand(required)
    if (need == measured) return LightMatch.Fits
    // Low plants tolerate indirect light; indirect plants tolerate bright
    // (diffuse, no direct sun) light as well.
    if (need == LightBand.Low && measured == LightBand.Indirect) return LightMatch.Fits
    if (need == LightBand.Indirect && measured == LightBand.Bright) return LightMatch.Fits
    return if (measured.ordinal < need.ordinal) LightMatch.TooDark else LightMatch.TooBright
}

/**
 * Dialog #18: reads the ambient light sensor (`TYPE_LIGHT`) without any
 * permission, shows current and short rolling-average lux, maps them to a
 * coarse light band and compares that against one plant (add/edit/detail) or
 * all existing plants (settings tool). No value leaves the device.
 */
@Composable
fun LightMeterDialog(
    requiredLight: String? = null,
    displayName: String? = null,
    plants: List<PlantLightNeed>? = null,
    onApply: ((String) -> Unit)? = null,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val sensorManager = remember {
        context.getSystemService(Context.SENSOR_SERVICE) as? SensorManager
    }
    val sensor = remember(sensorManager) {
        sensorManager?.getDefaultSensor(Sensor.TYPE_LIGHT)
    }
    var currentLux by remember { mutableStateOf<Float?>(null) }
    var averageLux by remember { mutableStateOf<Float?>(null) }
    val samples = remember { mutableListOf<Pair<Long, Float>>() }

    DisposableEffect(sensorManager, sensor) {
        if (sensorManager == null || sensor == null) {
            onDispose { }
        } else {
            val listener = object : SensorEventListener {
                override fun onSensorChanged(event: SensorEvent) {
                    val value = event.values.firstOrNull() ?: return
                    val now = SystemClock.elapsedRealtime()
                    samples.add(now to value)
                    while (samples.isNotEmpty() && now - samples.first().first > 3_000L) {
                        samples.removeAt(0)
                    }
                    currentLux = value
                    averageLux = samples.map { it.second }.average().toFloat()
                }

                override fun onAccuracyChanged(sensor: Sensor?, accuracy: Int) {
                    // Coarse orientation only; no calibration UI.
                }
            }
            sensorManager.registerListener(
                listener,
                sensor,
                SensorManager.SENSOR_DELAY_NORMAL,
            )
            onDispose { sensorManager.unregisterListener(listener) }
        }
    }

    val maxTextHeight = (LocalConfiguration.current.screenHeightDp * 0.58f).dp
    val average = averageLux
    val band = average?.let(::lightBandForLux)
    val categoryLabel = when (band) {
        LightBand.Low -> stringResource(R.string.light_low)
        LightBand.Indirect -> stringResource(R.string.light_indirect)
        LightBand.Bright -> stringResource(R.string.light_bright)
        LightBand.Direct -> stringResource(R.string.light_direct)
        null -> ""
    }
    val targetName = displayName?.takeIf { it.isNotBlank() }
        ?: stringResource(R.string.light_meter_this_plant)

    AlertDialog(
        onDismissRequest = onDismiss,
        modifier = Modifier.fillMaxWidth(0.95f),
        title = { Text(stringResource(R.string.light_meter_title)) },
        text = {
            Column(
                Modifier
                    .fillMaxWidth()
                    .heightIn(max = maxTextHeight)
                    .verticalScroll(rememberScrollState())
            ) {
                if (sensor == null) {
                    Text(
                        stringResource(R.string.light_meter_no_sensor),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                } else if (average == null || band == null) {
                    Text(
                        stringResource(R.string.light_meter_measuring),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                } else {
                    Text(
                        stringResource(
                            R.string.light_meter_current,
                            (currentLux ?: average).roundToInt(),
                        ),
                        style = MaterialTheme.typography.headlineSmall,
                    )
                    Text(
                        stringResource(R.string.light_meter_average, average.roundToInt()),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    Text(
                        stringResource(
                            R.string.light_meter_category,
                            categoryLabel,
                        ),
                        style = MaterialTheme.typography.titleMedium,
                        modifier = Modifier.padding(top = 4.dp),
                    )

                    if (requiredLight != null) {
                        val result = matchLight(requiredLight, band)
                        val text = stringResource(
                            when (result) {
                                LightMatch.Fits -> R.string.light_meter_match_fits
                                LightMatch.TooDark -> R.string.light_meter_match_too_dark
                                LightMatch.TooBright -> R.string.light_meter_match_too_bright
                            },
                            targetName,
                        )
                        Text(
                            text,
                            style = MaterialTheme.typography.bodyMedium,
                            color = if (result == LightMatch.Fits) {
                                MaterialTheme.colorScheme.primary
                            } else {
                                MaterialTheme.colorScheme.error
                            },
                            modifier = Modifier.padding(top = 8.dp),
                        )
                    } else if (plants != null && plants.isNotEmpty()) {
                        val fitCount = plants.count {
                            matchLight(it.light, band) == LightMatch.Fits
                        }
                        Text(
                            stringResource(
                                R.string.light_meter_plants_fit,
                                fitCount,
                                plants.size,
                            ),
                            style = MaterialTheme.typography.titleSmall,
                            modifier = Modifier.padding(top = 10.dp),
                        )
                        plants.forEach { plant ->
                            val result = matchLight(plant.light, band)
                            val line = stringResource(
                                when (result) {
                                    LightMatch.Fits -> R.string.light_meter_match_fits
                                    LightMatch.TooDark -> R.string.light_meter_match_too_dark
                                    LightMatch.TooBright -> R.string.light_meter_match_too_bright
                                },
                                plant.name,
                            )
                            Text(
                                "• $line",
                                style = MaterialTheme.typography.bodySmall,
                                color = if (result == LightMatch.Fits) {
                                    MaterialTheme.colorScheme.primary
                                } else {
                                    MaterialTheme.colorScheme.onSurfaceVariant
                                },
                                modifier = Modifier.padding(top = 2.dp),
                            )
                        }
                    }
                }
                Spacer(Modifier.height(10.dp))
                Text(
                    stringResource(R.string.light_meter_hint),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        },
        confirmButton = {
            if (onApply != null && band != null) {
                TextButton(onClick = {
                    onApply(band.key)
                    onDismiss()
                }) { Text(stringResource(R.string.light_meter_apply)) }
            } else {
                TextButton(onClick = onDismiss) {
                    Text(stringResource(R.string.action_close))
                }
            }
        },
        dismissButton = if (onApply != null && band != null) {
            {
                TextButton(onClick = onDismiss) {
                    Text(stringResource(R.string.action_close))
                }
            }
        } else {
            null
        },
    )
}
