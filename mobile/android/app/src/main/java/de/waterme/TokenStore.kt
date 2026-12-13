package de.waterme

import android.content.Context
import androidx.core.content.edit
import androidx.security.crypto.EncryptedSharedPreferences
import androidx.security.crypto.MasterKey

/**
 * Encrypted token storage backed by the Android Keystore.
 *
 * The Rust core never persists tokens; this class is the app-side owner of
 * OAuth credentials. Never log or export these values.
 */
class TokenStore(context: Context) {

    private val masterKey = MasterKey.Builder(context)
        .setKeyScheme(MasterKey.KeyScheme.AES256_GCM)
        .build()

    private val prefs = EncryptedSharedPreferences.create(
        context,
        PREFS_NAME,
        masterKey,
        EncryptedSharedPreferences.PrefKeyEncryptionScheme.AES256_SIV,
        EncryptedSharedPreferences.PrefValueEncryptionScheme.AES256_GCM,
    )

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
        private const val PREFS_NAME = "water_me_tokens"
    }
}
