package de.waterme

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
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
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import androidx.core.content.FileProvider
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.File

/**
 * Plant diary (#15): all Special Care completions and the last five waterings
 * written from the plant's perspective, plus a Polaroid-styled photo section.
 * Tapping the Polaroid opens the photo manager (up to 10 photos, profile photo
 * first, delete with confirmation for the profile photo, choose any photo as
 * new profile photo). All text comes from Rust / R.string resources.
 */
@Composable
fun PlantDiaryDialog(
    repo: WaterMeRepository,
    needle: String,
    onDismiss: () -> Unit,
    onChanged: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var diary by remember { mutableStateOf<JSONObject?>(null) }
    var loading by remember { mutableStateOf(true) }
    var error by remember { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    var photosOpen by remember { mutableStateOf(false) }
    var refreshKey by remember { mutableStateOf(0) }
    var confirmDeleteProfile by remember { mutableStateOf(false) }
    var pendingDeleteId by remember { mutableStateOf<String?>(null) }
    var pendingDeletePath by remember { mutableStateOf<String?>(null) }
    var pendingPhotoPath by remember { mutableStateOf<String?>(null) }

    fun refresh() {
        refreshKey++
        onChanged()
    }

    LaunchedEffect(needle, refreshKey) {
        if (diary == null) loading = true
        try {
            diary = repo.plantDiary(needle)
        } catch (e: Exception) {
            error = context.getString(R.string.error_generic, e.message ?: "")
        } finally {
            loading = false
        }
    }

    fun isReferenced(plant: JSONObject, path: String): Boolean {
        if (!plant.isNull("photo_path") && plant.optString("photo_path", "") == path) return true
        val photos = plant.optJSONArray("diary_photos") ?: return false
        for (index in 0 until photos.length()) {
            val photo = photos.optJSONObject(index) ?: continue
            if (!photo.isNull("path") && photo.optString("path", "") == path) return true
        }
        return false
    }

    fun performDelete(photoId: String, path: String?) {
        if (busy) return
        busy = true
        scope.launch {
            try {
                val plant = repo.removeDiaryPhoto(needle, photoId)
                if (!path.isNullOrBlank() && !isReferenced(plant, path)) {
                    runCatching { File(path).delete() }
                }
                error = ""
                refresh()
            } catch (e: Exception) {
                error = context.getString(R.string.error_generic, e.message ?: "")
            } finally {
                busy = false
            }
        }
    }

    fun requestDelete(photo: JSONObject) {
        val id = photo.optString("id")
        val path = if (photo.isNull("path")) null else photo.optString("path", "")
        if (photo.optBoolean("is_profile", false) || id == "profile") {
            pendingDeleteId = id
            pendingDeletePath = path
            confirmDeleteProfile = true
        } else {
            performDelete(id, path)
        }
    }

    fun setProfile(photoId: String) {
        if (busy) return
        busy = true
        scope.launch {
            try {
                repo.setDiaryProfilePhoto(needle, photoId)
                error = ""
                refresh()
            } catch (e: Exception) {
                error = context.getString(R.string.error_generic, e.message ?: "")
            } finally {
                busy = false
            }
        }
    }

    fun addSavedPhoto(saved: File) {
        busy = true
        scope.launch {
            try {
                repo.addDiaryPhoto(needle, saved.absolutePath)
                error = ""
                refresh()
            } catch (e: Exception) {
                saved.delete()
                error = context.getString(R.string.error_generic, e.message ?: "")
            } finally {
                busy = false
            }
        }
    }

    val takePicture = rememberLauncherForActivityResult(
        ActivityResultContracts.TakePicture()
    ) { success ->
        val captured = pendingPhotoPath
        pendingPhotoPath = null
        if (!success || captured == null) {
            if (captured != null) runCatching { File(captured).delete() }
            return@rememberLauncherForActivityResult
        }
        if (busy) return@rememberLauncherForActivityResult
        busy = true
        scope.launch {
            try {
                val saved = withContext(Dispatchers.IO) {
                    PhotoStore.saveFromFile(context, File(captured))
                }
                File(captured).delete()
                addSavedPhoto(saved)
            } catch (e: Exception) {
                runCatching { File(captured).delete() }
                error = context.getString(R.string.error_generic, e.message ?: "")
                busy = false
            }
        }
    }

    val pickImage = rememberLauncherForActivityResult(
        ActivityResultContracts.GetContent()
    ) { uri: Uri? ->
        if (uri == null) return@rememberLauncherForActivityResult
        if (busy) return@rememberLauncherForActivityResult
        busy = true
        scope.launch {
            try {
                val saved = withContext(Dispatchers.IO) {
                    PhotoStore.saveFromUri(context, uri)
                }
                addSavedPhoto(saved)
            } catch (e: Exception) {
                error = context.getString(R.string.error_generic, e.message ?: "")
                busy = false
            }
        }
    }

    fun launchCamera() {
        try {
            val file = File(context.cacheDir, "photos/diary-${System.currentTimeMillis()}.jpg")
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

    val maxTextHeight = (LocalConfiguration.current.screenHeightDp * 0.58f).dp
    val current = diary
    val plantName = current?.optString("name", "")?.takeIf { it.isNotBlank() } ?: ""
    val photos = current?.optJSONArray("photos") ?: JSONArray()
    val entries = current?.optJSONArray("entries") ?: JSONArray()
    val limit = current?.optInt("photo_limit", 10) ?: 10

    AlertDialog(
        onDismissRequest = onDismiss,
        modifier = Modifier.fillMaxWidth(0.95f),
        properties = DialogProperties(usePlatformDefaultWidth = false),
        title = {
            Column {
                Text(plantName)
                Text(
                    stringResource(R.string.diary_title),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        },
        text = {
            Column(
                Modifier
                    .fillMaxWidth()
                    .heightIn(max = maxTextHeight)
                    .verticalScroll(rememberScrollState())
            ) {
                if (loading) {
                    CircularProgressIndicator(Modifier.padding(16.dp))
                }
                if (error.isNotBlank()) {
                    Text(
                        error,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.error,
                        modifier = Modifier.padding(bottom = 6.dp),
                    )
                }
                // --- Stylised Polaroid "My photos" --------------------------
                val coverPhoto = (0 until photos.length())
                    .mapNotNull { photos.optJSONObject(it) }
                    .firstOrNull { !it.isNull("path") && it.optString("path", "").isNotBlank() }
                val coverPath = coverPhoto?.optString("path", "").orEmpty()
                Column(
                    Modifier
                        .fillMaxWidth()
                        .clickable(enabled = current != null) { photosOpen = true }
                        .padding(vertical = 6.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Column(
                        Modifier
                            .rotate(-1.5f)
                            .background(Color.White, RoundedCornerShape(3.dp))
                            .padding(8.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        Box(
                            Modifier
                                .width(150.dp)
                                .height(118.dp)
                                .background(Color(0xFFEEEEEE)),
                            contentAlignment = Alignment.Center,
                        ) {
                            if (coverPath.isNotBlank()) {
                                PlantPhoto(
                                    path = coverPath,
                                    modifier = Modifier.matchParentSize(),
                                    contentScale = ContentScale.Crop,
                                )
                            } else {
                                Text("📷", style = MaterialTheme.typography.headlineMedium)
                            }
                        }
                        Spacer(Modifier.height(5.dp))
                        Text(
                            stringResource(R.string.diary_my_photos),
                            color = Color(0xFF222222),
                            style = MaterialTheme.typography.labelLarge,
                        )
                        if (photos.length() > 0) {
                            Text(
                                "${photos.length()}/$limit",
                                color = Color(0xFF666666),
                                style = MaterialTheme.typography.bodySmall,
                            )
                        }
                    }
                    Text(
                        stringResource(R.string.diary_action),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.primary,
                        modifier = Modifier.padding(top = 4.dp),
                    )
                }

                // --- Timeline ----------------------------------------------
                if (!loading && entries.length() == 0) {
                    Text(
                        stringResource(R.string.diary_no_entries),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(vertical = 8.dp),
                    )
                }
                for (index in 0 until entries.length()) {
                    val entry = entries.optJSONObject(index) ?: continue
                    val kind = entry.optString("kind", "")
                    val emoji = when (kind) {
                        "watering" -> "💧"
                        "special_care" -> "🌿"
                        "photo" -> "📷"
                        else -> "🌱"
                    }
                    val date = formatDateValue(context, entry.optString("occurred_at"))
                    Row(
                        Modifier
                            .fillMaxWidth()
                            .padding(vertical = 4.dp)
                    ) {
                        Text(
                            emoji,
                            style = MaterialTheme.typography.titleMedium,
                            modifier = Modifier.width(30.dp),
                        )
                        Column(Modifier.weight(1f)) {
                            if (!date.isNullOrBlank()) {
                                Text(
                                    date,
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            Text(
                                entry.optString("text"),
                                style = MaterialTheme.typography.bodyMedium,
                            )
                            val note = entry.optString("notes", "")
                            if (note.isNotBlank()) {
                                Text(
                                    stringResource(R.string.diary_note, note),
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                        }
                    }
                }
            }
        },
        confirmButton = {
            Button(onClick = onDismiss) { Text(stringResource(R.string.action_close)) }
        },
    )

    if (photosOpen && current != null) {
        DiaryPhotosDialog(
            diary = current,
            busy = busy,
            error = error,
            onDismiss = {
                photosOpen = false
                error = ""
            },
            onAddCamera = ::launchCamera,
            onAddGallery = ::launchGallery,
            onDelete = ::requestDelete,
            onSetProfile = ::setProfile,
        )
    }

    if (confirmDeleteProfile) {
        AlertDialog(
            onDismissRequest = {
                confirmDeleteProfile = false
                pendingDeleteId = null
                pendingDeletePath = null
            },
            title = { Text(stringResource(R.string.diary_delete_profile_title)) },
            text = { Text(stringResource(R.string.diary_delete_profile_message)) },
            confirmButton = {
                Button(onClick = {
                    val id = pendingDeleteId
                    val path = pendingDeletePath
                    confirmDeleteProfile = false
                    pendingDeleteId = null
                    pendingDeletePath = null
                    if (id != null) performDelete(id, path)
                }) { Text(stringResource(R.string.action_delete)) }
            },
            dismissButton = {
                TextButton(onClick = {
                    confirmDeleteProfile = false
                    pendingDeleteId = null
                    pendingDeletePath = null
                }) { Text(stringResource(R.string.action_cancel)) }
            },
        )
    }
}

@Composable
private fun DiaryPhotosDialog(
    diary: JSONObject,
    busy: Boolean,
    error: String,
    onDismiss: () -> Unit,
    onAddCamera: () -> Unit,
    onAddGallery: () -> Unit,
    onDelete: (JSONObject) -> Unit,
    onSetProfile: (String) -> Unit,
) {
    val context = LocalContext.current
    val photos = diary.optJSONArray("photos") ?: JSONArray()
    val limit = diary.optInt("photo_limit", 10)
    val canAdd = diary.optBoolean("can_add_photo", photos.length() < limit)
    val maxTextHeight = (LocalConfiguration.current.screenHeightDp * 0.58f).dp

    AlertDialog(
        onDismissRequest = onDismiss,
        modifier = Modifier.fillMaxWidth(0.95f),
        properties = DialogProperties(usePlatformDefaultWidth = false),
        title = {
            Column {
                Text(stringResource(R.string.diary_my_photos))
                Text(
                    "${photos.length()}/$limit",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        },
        text = {
            Column(
                Modifier
                    .fillMaxWidth()
                    .heightIn(max = maxTextHeight)
                    .verticalScroll(rememberScrollState())
            ) {
                if (photos.length() == 0) {
                    Text(
                        stringResource(R.string.diary_no_photos),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(vertical = 8.dp),
                    )
                }
                for (index in 0 until photos.length()) {
                    val photo = photos.optJSONObject(index) ?: continue
                    val id = photo.optString("id")
                    val path = if (photo.isNull("path")) "" else photo.optString("path", "")
                    val isProfile = photo.optBoolean("is_profile", false) || id == "profile"
                    val exists = path.isNotBlank() && File(path).isFile
                    Column(
                        Modifier
                            .fillMaxWidth()
                            .padding(vertical = 6.dp)
                            .background(Color.White, RoundedCornerShape(4.dp))
                            .padding(8.dp)
                    ) {
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .height(170.dp)
                                .background(Color(0xFFEEEEEE)),
                            contentAlignment = Alignment.Center,
                        ) {
                            if (exists) {
                                PlantPhoto(
                                    path = path,
                                    modifier = Modifier.matchParentSize(),
                                    contentScale = ContentScale.Crop,
                                )
                            } else {
                                Text(
                                    stringResource(R.string.diary_photo_missing),
                                    color = Color(0xFF666666),
                                )
                            }
                        }
                        Spacer(Modifier.height(4.dp))
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Text(
                                if (isProfile) {
                                    stringResource(R.string.diary_profile_badge)
                                } else {
                                    formatDateValue(context, photo.optString("added_at")) ?: ""
                                },
                                color = Color(0xFF222222),
                                style = MaterialTheme.typography.labelMedium,
                                modifier = Modifier.weight(1f),
                            )
                            if (!isProfile) {
                                TextButton(
                                    onClick = { onSetProfile(id) },
                                    enabled = !busy,
                                ) {
                                    Text(
                                        stringResource(R.string.diary_set_profile_photo),
                                        color = Color(0xFF1B5E20),
                                    )
                                }
                            }
                            TextButton(
                                onClick = { onDelete(photo) },
                                enabled = !busy,
                            ) {
                                Text(
                                    stringResource(R.string.action_delete),
                                    color = Color(0xFFB71C1C),
                                )
                            }
                        }
                    }
                }
                if (error.isNotBlank()) {
                    Text(
                        error,
                        color = MaterialTheme.colorScheme.error,
                        style = MaterialTheme.typography.bodySmall,
                        modifier = Modifier.padding(top = 4.dp),
                    )
                }
                Spacer(Modifier.height(8.dp))
                if (canAdd) {
                    Text(
                        stringResource(R.string.diary_add_photo),
                        style = MaterialTheme.typography.titleSmall,
                    )
                    Row(Modifier.fillMaxWidth()) {
                        TextButton(
                            onClick = onAddCamera,
                            enabled = !busy,
                            modifier = Modifier.weight(1f),
                        ) { Text(stringResource(R.string.action_camera)) }
                        TextButton(
                            onClick = onAddGallery,
                            enabled = !busy,
                            modifier = Modifier.weight(1f),
                        ) { Text(stringResource(R.string.action_gallery)) }
                    }
                } else {
                    Text(
                        stringResource(R.string.diary_photo_limit, limit),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) { Text(stringResource(R.string.action_close)) }
        },
    )
}
