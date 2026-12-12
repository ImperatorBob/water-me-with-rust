package de.waterme

import android.content.Context
import android.net.Uri
import androidx.browser.customtabs.CustomTabsIntent
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject
import uniffi.water_me_ffi.oauthBegin
import uniffi.water_me_ffi.oauthExchangeCode
import uniffi.water_me_ffi.oauthRefresh

/**
 * OAuth 2.0 PKCE flow for Android.
 *
 * The crypto + token exchange live in Rust (`water-me-oauth`), exposed via
 * UniFFI. The app only opens the URL in a Chrome Custom Tab, receives the
 * redirect and hands the code back.
 *
 * Template: `TokenStore` (EncryptedSharedPreferences / Keystore) and the
 * deep-link handling in the Activity are app wiring, not library code.
 */
class OAuthFlow(
    private val context: Context,
    private val clientIds: Map<String, String>,
    private val redirectUri: String,
) {
    data class Session(
        val provider: String,
        val clientId: String,
        val verifier: String,
        val state: String,
    )

    private var pending: Session? = null

    /** Start the flow and open the authorization URL. */
    fun start(provider: String) {
        val clientId = requireNotNull(clientIds[provider]) { "clientId für $provider fehlt" }
        val json = JSONObject(oauthBegin(provider, clientId, redirectUri))
        pending = Session(
            provider = provider,
            clientId = clientId,
            verifier = json.getString("code_verifier"),
            state = json.getString("state"),
        )
        CustomTabsIntent.Builder().build()
            .launchUrl(context, Uri.parse(json.getString("auth_url")))
    }

    /** Call from the Activity's deep-link Intent. Verifies `state` (CSRF). */
    suspend fun handleRedirect(uri: Uri): String = withContext(Dispatchers.IO) {
        val session = checkNotNull(pending) { "kein laufender OAuth-Flow" }
        check(uri.getQueryParameter("state") == session.state) { "state mismatch" }
        val code = checkNotNull(uri.getQueryParameter("code")) { "kein code im Redirect" }
        val json = JSONObject(
            oauthExchangeCode(
                session.provider, session.clientId, redirectUri, code, session.verifier
            )
        )
        pending = null
        // Zugriffstoken (und json.optString("refresh_token")) verschlüsselt in
        // EncryptedSharedPreferences / Android Keystore ablegen.
        json.getString("access_token")
    }

    suspend fun refresh(provider: String, refreshToken: String): String =
        withContext(Dispatchers.IO) {
            val clientId = requireNotNull(clientIds[provider])
            JSONObject(oauthRefresh(provider, clientId, refreshToken))
                .getString("access_token")
        }
}
