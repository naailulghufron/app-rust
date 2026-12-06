//! "Sign in with Microsoft" against Microsoft Entra ID, using the OAuth 2.0 authorization code
//! flow with PKCE. Credentials come from System Settings, not `.env`.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::http::client;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::models::MicrosoftSettings;

const AUTHORITY: &str = "https://login.microsoftonline.com";
const USERINFO: &str = "https://graph.microsoft.com/oidc/userinfo";
const SCOPES: &str = "openid profile email User.Read";

/// Values that let any Microsoft organization (or personal account) in.
pub const MULTI_TENANT: [&str; 3] = ["common", "organizations", "consumers"];

pub fn callback_url() -> String {
    format!(
        "{}/auth/microsoft/callback",
        laravel::config().app.url.trim_end_matches('/')
    )
}

/// A one-time login attempt: `state` stops cross-site request forgery, `verifier` is the PKCE secret.
pub struct Attempt {
    pub state: String,
    pub verifier: String,
}

impl Attempt {
    pub fn generate() -> Self {
        Attempt {
            state: laravel::str::random(40),
            verifier: laravel::str::random(64),
        }
    }
}

pub fn authorize_url(settings: &MicrosoftSettings, attempt: &Attempt) -> String {
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(attempt.verifier.as_bytes()));
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("client_id", settings.client_id.trim())
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", &callback_url())
        .append_pair("response_mode", "query")
        .append_pair("scope", SCOPES)
        .append_pair("state", &attempt.state)
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("prompt", "select_account")
        .finish();

    format!(
        "{AUTHORITY}/{}/oauth2/v2.0/authorize?{query}",
        settings.tenant_id.trim()
    )
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
}

#[derive(Deserialize)]
pub struct Profile {
    pub sub: String,
    pub name: Option<String>,
    pub email: Option<String>,
    pub preferred_username: Option<String>,
}

impl Profile {
    /// The work email, falling back to the sign-in name (a UPN, which is an email-shaped address).
    pub fn email(&self) -> Option<String> {
        self.email
            .as_deref()
            .or(self.preferred_username.as_deref())
            .filter(|value| value.contains('@'))
            .map(str::to_lowercase)
    }
}

/// Exchanges the authorization code for a token, then reads who signed in.
pub async fn complete(settings: &MicrosoftSettings, code: &str, verifier: &str) -> laravel::Result<Profile> {
    let secret = settings.client_secret()?.unwrap_or_default();
    let token_url = format!("{AUTHORITY}/{}/oauth2/v2.0/token", settings.tenant_id.trim());
    let redirect = callback_url();

    let response = client::post(&token_url)
        .form([
            ("client_id", settings.client_id.trim()),
            ("client_secret", secret.as_str()),
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", redirect.as_str()),
            ("code_verifier", verifier),
            ("scope", SCOPES),
        ])
        .await
        .map_err(|error| laravel::Error::msg(format!("Microsoft is unreachable: {error}")))?;

    if !response.successful() {
        // Microsoft's error body says why (expired secret, wrong redirect URI…) and holds no secrets.
        let reason = response.json::<serde_json::Value>().ok().and_then(|body| {
            body["error_description"]
                .as_str()
                .map(|text| text.lines().next().unwrap_or(text).to_string())
        });
        return Err(laravel::Error::msg(
            reason.unwrap_or_else(|| format!("token request failed ({})", response.status())),
        ));
    }

    let token: TokenResponse = response.json()?;

    client::get(USERINFO)
        .token(&token.access_token)
        .ensure_successful()
        .await
        .map_err(|error| laravel::Error::msg(format!("Couldn't read the Microsoft profile: {error}")))?
        .json()
        .map_err(Into::into)
}

/// Compares two secrets without leaking how many characters matched.
pub fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |diff, (x, y)| diff | (x ^ y)) == 0
}
