package de.waterme

import android.content.Context
import android.util.Log
import java.io.File
import java.util.Date

/**
 * Lightweight crash logger: writes the last uncaught exception stack trace to
 * `filesDir/last-crash.txt` so a startup crash can be inspected even without
 * a live `adb logcat` session. Debug builds can read it with
 * `adb shell run-as de.waterme cat files/last-crash.txt`.
 */
object CrashLog {
    private const val FILE_NAME = "last-crash.txt"
    private const val TAG = "WaterMe"

    fun install(context: Context) {
        val app = context.applicationContext
        val previous = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { thread, throwable ->
            runCatching {
                val text = buildString {
                    appendLine("time=${Date()}")
                    appendLine("thread=${thread.name}")
                    append(Log.getStackTraceString(throwable))
                }
                File(app.filesDir, FILE_NAME).writeText(text)
                EventLog.append(app, "crash", text)
            }
            previous?.uncaughtException(thread, throwable)
        }
    }

    fun lastCrash(context: Context): String? =
        runCatching {
            File(context.filesDir, FILE_NAME).takeIf { it.isFile }?.readText()
        }.getOrNull()
}
