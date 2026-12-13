package de.waterme

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ListItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch
import org.json.JSONObject

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PlantListScreen(repo: WaterMeRepository, onConnect: () -> Unit) {
    var plants by remember { mutableStateOf<List<JSONObject>>(emptyList()) }
    var due by remember { mutableStateOf(0) }
    var message by remember { mutableStateOf("") }
    val scope = rememberCoroutineScope()

    suspend fun reload() {
        try {
            val array = repo.plants()
            plants = (0 until array.length()).map { array.getJSONObject(it) }
            due = repo.due().length()
        } catch (e: Exception) {
            message = "Fehler: ${e.message}"
        }
    }

    LaunchedEffect(Unit) { reload() }

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text("Water Me · $due fällig") },
                actions = {
                    TextButton(onClick = onConnect) { Text("Verbinden") }
                    TextButton(onClick = {
                        scope.launch {
                            try {
                                repo.sync("local", null)
                                message = "Lokaler Sync erfolgreich"
                                reload()
                            } catch (e: Exception) {
                                message = "Sync: ${e.message}"
                            }
                        }
                    }) { Text("Sync") }
                }
            )
        }
    ) { padding ->
        Column(Modifier.padding(padding)) {
            if (message.isNotEmpty()) {
                Text(message, modifier = Modifier.padding(8.dp))
            }
            LazyColumn {
                items(plants, key = { it.getString("id") }) { plant ->
                    val schedule = plant.getJSONObject("schedule")
                    ListItem(
                        headlineContent = { Text(plant.getString("name")) },
                        supportingContent = {
                            Text(
                                "alle ${schedule.getInt("interval_days")} Tage · " +
                                    "${schedule.getInt("amount_ml")} ml"
                            )
                        },
                        trailingContent = {
                            Button(onClick = {
                                scope.launch {
                                    try {
                                        repo.water(plant.getString("name"))
                                        reload()
                                    } catch (e: Exception) {
                                        message = "Fehler: ${e.message}"
                                    }
                                }
                            }) { Text("Gießen") }
                        }
                    )
                }
            }
        }
    }
}
