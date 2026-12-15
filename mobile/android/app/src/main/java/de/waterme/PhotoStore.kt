package de.waterme

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.media.ExifInterface
import android.net.Uri
import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import kotlin.math.max
import kotlin.math.roundToInt

/**
 * Resize + recompress plant photos before storing them under filesDir/photos.
 * Every photo is capped at 1600 px on its longest side and saved as JPEG at
 * quality 82 with the EXIF rotation applied, keeping storage small.
 */
object PhotoStore {
    private const val MAX_DIMENSION = 1600
    private const val JPEG_QUALITY = 82

    /** Copy a content:// URI (gallery) into the app photo store. */
    fun saveFromUri(context: Context, uri: Uri): File {
        val tempDir = File(context.cacheDir, "photos").apply { mkdirs() }
        val temp = File(tempDir, "import-${System.currentTimeMillis()}.jpg")
        try {
            val input = context.contentResolver.openInputStream(uri)
                ?: throw IOException("Cannot open $uri")
            input.use { source ->
                FileOutputStream(temp).use { dest ->
                    source.copyTo(dest)
                }
            }
            return saveFromFile(context, temp)
        } finally {
            temp.delete()
        }
    }

    /** Compress a captured/imported image file into the app photo store. */
    fun saveFromFile(context: Context, source: File): File {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(source.absolutePath, bounds)
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0) {
            throw IOException("Unreadable image: ${source.name}")
        }

        val options = BitmapFactory.Options().apply {
            inSampleSize = sampleSize(bounds.outWidth, bounds.outHeight)
        }
        val decoded = BitmapFactory.decodeFile(source.absolutePath, options)
            ?: throw IOException("Could not decode image: ${source.name}")

        val resized = try {
            scaleToMaxDimension(decoded)
        } catch (e: Exception) {
            decoded.recycle()
            throw e
        }
        if (resized !== decoded) decoded.recycle()

        var oriented: Bitmap? = null
        try {
            oriented = applyExifRotation(source, resized)
            val destDir = File(context.filesDir, "photos").apply { mkdirs() }
            val dest = File(destDir, "plant-${System.currentTimeMillis()}.jpg")
            try {
                FileOutputStream(dest).use { out ->
                    if (!oriented.compress(Bitmap.CompressFormat.JPEG, JPEG_QUALITY, out)) {
                        throw IOException("JPEG compression failed")
                    }
                }
            } catch (e: Exception) {
                dest.delete()
                throw e
            }
            return dest
        } finally {
            if (oriented != null && oriented !== resized) {
                resized.recycle()
                oriented.recycle()
            } else {
                resized.recycle()
            }
        }
    }

    private fun sampleSize(width: Int, height: Int): Int {
        var sample = 1
        var w = width
        var h = height
        while (w / 2 >= MAX_DIMENSION || h / 2 >= MAX_DIMENSION) {
            w /= 2
            h /= 2
            sample *= 2
        }
        return sample
    }

    private fun scaleToMaxDimension(bitmap: Bitmap): Bitmap {
        val longest = max(bitmap.width, bitmap.height)
        if (longest <= MAX_DIMENSION) return bitmap
        val ratio = MAX_DIMENSION.toFloat() / longest
        val width = (bitmap.width * ratio).roundToInt().coerceAtLeast(1)
        val height = (bitmap.height * ratio).roundToInt().coerceAtLeast(1)
        return Bitmap.createScaledBitmap(bitmap, width, height, true)
    }

    private fun applyExifRotation(source: File, bitmap: Bitmap): Bitmap {
        val orientation = try {
            ExifInterface(source.absolutePath).getAttributeInt(
                ExifInterface.TAG_ORIENTATION,
                ExifInterface.ORIENTATION_NORMAL,
            )
        } catch (e: Exception) {
            ExifInterface.ORIENTATION_NORMAL
        }
        val matrix = Matrix()
        when (orientation) {
            ExifInterface.ORIENTATION_ROTATE_90 -> matrix.postRotate(90f)
            ExifInterface.ORIENTATION_ROTATE_180 -> matrix.postRotate(180f)
            ExifInterface.ORIENTATION_ROTATE_270 -> matrix.postRotate(270f)
            ExifInterface.ORIENTATION_FLIP_HORIZONTAL -> matrix.postScale(-1f, 1f)
            ExifInterface.ORIENTATION_FLIP_VERTICAL -> matrix.postScale(1f, -1f)
            ExifInterface.ORIENTATION_TRANSPOSE -> {
                matrix.postRotate(90f)
                matrix.postScale(-1f, 1f)
            }
            ExifInterface.ORIENTATION_TRANSVERSE -> {
                matrix.postRotate(270f)
                matrix.postScale(-1f, 1f)
            }
            else -> return bitmap
        }
        return Bitmap.createBitmap(bitmap, 0, 0, bitmap.width, bitmap.height, matrix, true)
    }
}
