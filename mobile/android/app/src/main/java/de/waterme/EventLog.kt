package de.waterme

import android.content.Context
import android.os.Build
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Persistent in-app event log (`filesDir/waterme-log.txt`) for sync, photo,
 * reminder and crash events. The file is bounded: when it grows beyond
 * [MAX_BYTES] only the newest [KEEP_BYTES] are kept (line-aligned).
 *
 * The log is private to the app and only leaves the device when the user
 * copies it or attaches it to a bug report from the settings.
 */
object EventLog {
    private const val FILE_NAME = "waterme-log.txt"
    private const val MAX_BYTES = 64 * 1024
    private const val KEEP_BYTES = 32 * 1024

    @Synchronized
    fun append(context: Context, category: String, message: String) {
        val app = context.applicationContext
        runCatching {
            val file = File(app.filesDir, FILE_NAME)
            file.appendText("${timestamp()} [$category] $message\n")
            if (file.length() > MAX_BYTES) {
                val bytes = file.readBytes()
                val tail = bytes.copyOfRange(bytes.size - KEEP_BYTES, bytes.size)
                val boundary = tail.indexOf('\n'.code.toByte())
                val start = if (boundary >= 0) boundary + 1 else 0
                file.writeBytes(tail.copyOfRange(start, tail.size))
            }
        }
    }

    /** Full log text, oldest entry first; empty when nothing was logged yet. */
    fun read(context: Context): String =
        runCatching {
            File(context.applicationContext.filesDir, FILE_NAME)
                .takeIf { it.isFile }
                ?.readText()
                .orEmpty()
        }.getOrDefault("")

    /**
     * Log plus device/app header and the last crash stack trace, suitable for
     * pasting into a GitHub issue. Contains no plant data or credentials.
     */
    fun diagnostics(context: Context, appVersion: String): String = buildString {
        appendLine("Water Me $appVersion")
        appendLine(
            "Android ${Build.VERSION.RELEASE} (SDK ${Build.VERSION.SDK_INT}), " +
                "${Build.MANUFACTURER} ${Build.MODEL}"
        )
        appendLine("Locale ${Locale.getDefault().toLanguageTag()}")
        appendLine("--- log ---")
        val log = read(context)
        append(log)
        if (log.isNotEmpty() && !log.endsWith("\n")) appendLine()
        val crash = CrashLog.lastCrash(context)
        if (!crash.isNullOrBlank()) {
            appendLine("--- last crash ---")
            appendLine(crash)
        }
    }

    private fun timestamp(): String =
        SimpleDateFormat("yyyy-MM-dd HH:mm:ss", Locale.US).format(Date())
}
