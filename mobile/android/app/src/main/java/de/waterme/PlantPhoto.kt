package de.waterme

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import androidx.compose.foundation.Image
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File

/**
 * Shows a stored plant photo. Photos are already compressed by [PhotoStore],
 * but list rows decode a downsampled copy so scrolling many plants stays
 * memory friendly. Renders nothing when the file is missing (e.g. a backup
 * imported on another device only carries the path).
 */
@Composable
fun PlantPhoto(
    path: String?,
    modifier: Modifier = Modifier,
    contentScale: ContentScale = ContentScale.Crop,
) {
    if (path.isNullOrBlank()) return
    val bitmap by produceState<Bitmap?>(initialValue = null, path) {
        value = withContext(Dispatchers.IO) {
            runCatching { decodeSampled(File(path)) }.getOrNull()
        }
    }
    bitmap?.let { image ->
        Image(
            bitmap = image.asImageBitmap(),
            contentDescription = null,
            contentScale = contentScale,
            modifier = modifier,
        )
    }
}

/** Longest edge of the decoded bitmap for list rows / dialog previews. */
private const val MAX_PHOTO_DIMENSION = 480

private fun decodeSampled(file: File): Bitmap? {
    if (!file.isFile) return null
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    BitmapFactory.decodeFile(file.absolutePath, bounds)
    if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null

    var sample = 1
    var width = bounds.outWidth
    var height = bounds.outHeight
    while (width / 2 >= MAX_PHOTO_DIMENSION || height / 2 >= MAX_PHOTO_DIMENSION) {
        width /= 2
        height /= 2
        sample *= 2
    }
    return BitmapFactory.decodeFile(
        file.absolutePath,
        BitmapFactory.Options().apply { inSampleSize = sample },
    )
}
