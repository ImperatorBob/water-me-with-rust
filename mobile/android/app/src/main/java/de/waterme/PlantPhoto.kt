package de.waterme

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import androidx.compose.foundation.Image
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.BiasAlignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.unit.IntSize
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File

/**
 * Shows a stored plant photo. Photos are already compressed by [PhotoStore],
 * but list rows decode a downsampled copy so scrolling many plants stays
 * memory friendly. Renders nothing when the file is missing (e.g. a backup
 * imported on another device only carries the path).
 *
 * [focusX] / [focusY] (0..1, default centre) choose which part of the photo
 * stays visible when it is cropped to the row/band aspect ratio.
 */
@Composable
fun PlantPhoto(
    path: String?,
    modifier: Modifier = Modifier,
    contentScale: ContentScale = ContentScale.Crop,
    focusX: Float = 0.5f,
    focusY: Float = 0.5f,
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
            alignment = cropAlignment(focusX, focusY),
            modifier = modifier,
        )
    }
}

/**
 * Wide preview band showing exactly the crop the plant card uses. Dragging
 * the photo shifts [focusX] / [focusY]; the values are persisted on the plant
 * so the list and detail view keep the same crop.
 */
@Composable
fun PlantPhotoCropPreview(
    path: String?,
    focusX: Float,
    focusY: Float,
    onFocusChange: (Float, Float) -> Unit,
    modifier: Modifier = Modifier,
) {
    if (path.isNullOrBlank()) return
    val bitmap by produceState<Bitmap?>(initialValue = null, path) {
        value = withContext(Dispatchers.IO) {
            runCatching { decodeSampled(File(path)) }.getOrNull()
        }
    }
    var bandSize by remember { mutableStateOf(IntSize.Zero) }
    val currentFocusX = rememberUpdatedState(focusX)
    val currentFocusY = rememberUpdatedState(focusY)
    val currentOnFocusChange = rememberUpdatedState(onFocusChange)

    Box(
        modifier
            .onSizeChanged { bandSize = it }
            .pointerInput(path, bandSize, bitmap) {
                val image = bitmap ?: return@pointerInput
                if (bandSize.width <= 0 || bandSize.height <= 0) return@pointerInput
                // Same cover scaling as ContentScale.Crop: the photo overflows
                // the band by this much, so a drag maps 1:1 to the crop shift.
                val scale = maxOf(
                    bandSize.width.toFloat() / image.width,
                    bandSize.height.toFloat() / image.height,
                )
                val overflowX = (image.width * scale - bandSize.width).coerceAtLeast(1f)
                val overflowY = (image.height * scale - bandSize.height).coerceAtLeast(1f)
                detectDragGestures { change, dragAmount ->
                    change.consume()
                    val nextX = (currentFocusX.value - dragAmount.x / overflowX)
                        .coerceIn(0f, 1f)
                    val nextY = (currentFocusY.value - dragAmount.y / overflowY)
                        .coerceIn(0f, 1f)
                    currentOnFocusChange.value(nextX, nextY)
                }
            }
    ) {
        bitmap?.let { image ->
            Image(
                bitmap = image.asImageBitmap(),
                contentDescription = null,
                contentScale = ContentScale.Crop,
                alignment = cropAlignment(focusX, focusY),
                modifier = Modifier.matchParentSize(),
            )
        }
    }
}

/** Maps a 0..1 photo focus to Compose's -1..1 crop alignment. */
private fun cropAlignment(focusX: Float, focusY: Float): BiasAlignment =
    BiasAlignment(
        horizontalBias = focusX.coerceIn(0f, 1f) * 2f - 1f,
        verticalBias = focusY.coerceIn(0f, 1f) * 2f - 1f,
    )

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
