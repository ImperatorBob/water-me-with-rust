import Foundation
import AuthenticationServices

/// OAuth 2.0 PKCE for iOS.
///
/// Crypto + token exchange live in Rust (`water-me-oauth`); this class only
/// drives `ASWebAuthenticationSession` and hands the code back.
/// Template: Keychain storage and the scene's window are app wiring.
struct OAuthSession {
    let provider: String
    let clientId: String
    let redirectUri: String
    let verifier: String
    let state: String
}

enum OAuthFlowError: Error {
    case invalidResponse
    case missingCode
    case stateMismatch
}

@MainActor
final class OAuthFlow: NSObject, ASWebAuthenticationPresentationContextProviding {

    private var pending: OAuthSession?

    func presentationAnchor(for session: ASWebAuthenticationSession) -> ASPresentationAnchor {
        // Echte App: das aktive UIWindow der Scene zurückgeben.
        ASPresentationAnchor()
    }

    /// Start the flow and return the access token. Store it (and
    /// `refresh_token`) encrypted in the Keychain.
    func start(provider: String, clientId: String, redirectUri: String) async throws -> String {
        let json = try oauthBegin(provider: provider, clientId: clientId, redirectUri: redirectUri)
        let data = Data(json.utf8)
        guard
            let obj = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any],
            let authUrl = obj["auth_url"] as? String,
            let verifier = obj["code_verifier"] as? String,
            let state = obj["state"] as? String,
            let url = URL(string: authUrl)
        else { throw OAuthFlowError.invalidResponse }

        let session = OAuthSession(
            provider: provider, clientId: clientId, redirectUri: redirectUri,
            verifier: verifier, state: state
        )
        pending = session

        let scheme = URL(string: redirectUri)?.scheme
        let callback = try await withCheckedThrowingContinuation { continuation in
            let web = ASWebAuthenticationSession(url: url, callbackURLScheme: scheme) { url, error in
                if let error {
                    continuation.resume(throwing: error)
                } else if let url {
                    continuation.resume(returning: url)
                } else {
                    continuation.resume(throwing: OAuthFlowError.missingCode)
                }
            }
            web.presentationContextProvider = self
            web.start()
        }

        let items = URLComponents(url: callback, resolvingAgainstBaseURL: false)?.queryItems ?? []
        guard items.first(where: { $0.name == "state" })?.value == session.state else {
            throw OAuthFlowError.stateMismatch
        }
        guard let code = items.first(where: { $0.name == "code" })?.value else {
            throw OAuthFlowError.missingCode
        }

        let tokenJson = try oauthExchangeCode(
            provider: session.provider,
            clientId: session.clientId,
            redirectUri: session.redirectUri,
            code: code,
            codeVerifier: session.verifier
        )
        pending = nil
        let tokenData = Data(tokenJson.utf8)
        guard
            let token = (try? JSONSerialization.jsonObject(with: tokenData)) as? [String: Any],
            let accessToken = token["access_token"] as? String
        else { throw OAuthFlowError.invalidResponse }

        // accessToken + token["refresh_token"] verschlüsselt im Keychain sichern.
        return accessToken
    }

    func refresh(provider: String, clientId: String, refreshToken: String) throws -> String {
        let json = try oauthRefresh(
            provider: provider, clientId: clientId, refreshToken: refreshToken
        )
        let data = Data(json.utf8)
        guard
            let token = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any],
            let accessToken = token["access_token"] as? String
        else { throw OAuthFlowError.invalidResponse }
        return accessToken
    }
}
