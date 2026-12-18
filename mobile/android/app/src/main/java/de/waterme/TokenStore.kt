package de.waterme

import android.content.Context
import android.content.SharedPreferences
import android.util.Log
import androidx.core.content.edit
import androidx.security.crypto.EncryptedSharedPreferences
import androidx.security.crypto.MasterKey

/**
 * Encrypted token storage backed by the Android Keystore.
 *
 * The Rust core never persists tokens; this class is the app-side owner of
 * OAuth credentials. Never log or export these values.
 *
 * Opening the encrypted preferences is lazy and self-healing: Android Auto
 * Backup can restore the encrypted SharedPreferences file onto a fresh
 * install while the Android Keystore key is intentionally not backed up.
 * Decrypting such restored data throws on the first access (and used to crash
 * the app at startup because the store was created eagerly in
 * `MainActivity.onCreate`). On failure the stale encrypted file is discarded
 * and recreated; OAuth tokens are device-local and can simply be obtained
 * again.
 */
class TokenStore(context: Context) {

    private val appContext = context.applicationContext
    private val prefs: SharedPreferences by lazy { openPrefs() }

    private fun createPrefs(): SharedPreferences {
        val masterKey = MasterKey.Builder(appContext)
            .setKeyScheme(MasterKey.KeyScheme.AES256_GCM)
            .build()
        return EncryptedSharedPreferences.create(
            appContext,
            PREFS_NAME,
            masterKey,
            EncryptedSharedPreferences.PrefKeyEncryptionScheme.AES256_SIV,
            EncryptedSharedPreferences.PrefValueEncryptionScheme.AES256_GCM,
        )
    }

    private fun openPrefs(): SharedPreferences {
        return try {
            createPrefs()
        } catch (first: Exception) {
            Log.w(TAG, "encrypted token store unreadable, recreating: ${first.message}")
            runCatching { appContext.deleteSharedPreferences(PREFS_NAME) }
            // If the Keystore itself is broken this may fail again; the lazy
            // getter only runs in the optional OAuth path, whose callers catch
            // and log the error, so app startup is never affected.
            createPrefs()
        }
    }

    fun save(provider: String, accessToken: String, refreshToken: String?) {
        prefs.edit {
            putString("$provider.access", accessToken)
            if (refreshToken != null) {
                putString("$provider.refresh", refreshToken)
            }
        }
    }

    fun accessToken(provider: String): String? =
        prefs.getString("$provider.access", null)

    fun refreshToken(provider: String): String? =
        prefs.getString("$provider.refresh", null)

    fun clear(provider: String) {
        prefs.edit {
            remove("$provider.access")
            remove("$provider.refresh")
        }
    }

    companion object {
        private const val TAG = "WaterMe"
        private const val PREFS_NAME = "water_me_tokens"
    }
}
