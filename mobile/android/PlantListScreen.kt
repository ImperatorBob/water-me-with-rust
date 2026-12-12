package de.waterme

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ListItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import org.json.JSONObject

class PlantsViewModel(private val repo: WaterMeRepository) : ViewModel() {
    private val _plants = MutableStateFlow<List<JSONObject>>(emptyList())
    val plants: StateFlow<List<JSONObject>> = _plants
    private val _due = MutableStateFlow(0)
    val due: StateFlow<Int> = _due

    fun reload() = viewModelScope.launch(Dispatchers.IO) {
        val array = repo.plants()
        _plants.value = (0 until array.length()).map { array.getJSONObject(it) }
        _due.value = repo.due().length()
    }

    fun water(name: String) = viewModelScope.launch(Dispatchers.IO) {
        repo.water(name)
        reload()
    }

    /** `token` comes from OAuthFlow; null for local-folder sync. */
    fun sync(token: String?) = viewModelScope.launch(Dispatchers.IO) {
        repo.sync("google-drive", token)
        reload()
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PlantListScreen(viewModel: PlantsViewModel) {
    val plants by viewModel.plants.collectAsState()
    val due by viewModel.due.collectAsState()
    LaunchedEffect(Unit) { viewModel.reload() }

    Scaffold(
        topBar = { TopAppBar(title = { Text("Water Me · $due fällig") }) }
    ) { padding ->
        LazyColumn(Modifier.padding(padding)) {
            items(plants) { plant ->
                val schedule = plant.getJSONObject("schedule")
                ListItem(
                    headlineContent = { Text(plant.getString("name")) },
                    supportingContent = {
                        Text("alle ${schedule.getInt("interval_days")} Tage · ${schedule.getInt("amount_ml")} ml")
                    },
                    trailingContent = {
                        Button(onClick = { viewModel.water(plant.getString("name")) }) {
                            Text("Gießen")
                        }
                    }
                )
            }
        }
    }
}
