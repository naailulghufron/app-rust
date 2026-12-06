use laravel::auth::Auth;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{dashboard, session};
use crate::models::{LogEntry, MicrosoftSettings, Role, SettingsGroup, User};
use crate::sso::{self, Attempt};

const STATE_KEY: &str = "sso.microsoft.state";
const VERIFIER_KEY: &str = "sso.microsoft.verifier";

#[laravel::query]
pub struct Callback {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

pub async fn redirect(session: Session) -> laravel::Result<Redirect> {
    let settings = usable_settings().await?;
    let attempt = Attempt::generate();

    session.put(STATE_KEY, &attempt.state);
    session.put(VERIFIER_KEY, &attempt.verifier);

    Ok(Redirect::to(sso::authorize_url(&settings, &attempt)))
}

pub async fn callback(
    Query(callback): Query<Callback>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<Redirect> {
    let settings = usable_settings().await?;
    let session = request.session()?;
    let expected_state: Option<String> = session.pull(STATE_KEY);
    let verifier: Option<String> = session.pull(VERIFIER_KEY);

    if let Some(error) = callback.error {
        let reason = callback.error_description.unwrap_or(error);
        return refuse(None, reason.lines().next().unwrap_or("cancelled")).await;
    }

    // The state must match the one this browser was given, or the response belongs to someone else.
    let state_matches = matches!((&callback.state, &expected_state), (Some(got), Some(want)) if sso::same(got, want));
    let (Some(code), Some(verifier), true) = (callback.code, verifier, state_matches) else {
        return refuse(
            None,
            "the sign-in request expired or didn't come from this browser. Try again.",
        )
        .await;
    };

    let profile = match sso::complete(&settings, &code, &verifier).await {
        Ok(profile) => profile,
        Err(error) => {
            tracing::error!(%error, "microsoft sign-in failed");
            return refuse(None, &error.to_string()).await;
        }
    };

    let Some(email) = profile.email() else {
        return refuse(None, "your Microsoft account has no email address.").await;
    };

    if !settings.allows(&email) {
        return refuse(None, &format!("{email} is not in an allowed domain.")).await;
    }

    let mut user = match User::first_where(User::email.eq(&email)).await? {
        Some(user) => user,
        None if settings.auto_create => provision(&email, profile.name.as_deref(), &profile.sub, &settings).await?,
        None => return refuse(None, &format!("{email} has no account in this application.")).await,
    };

    if !user.is_active {
        return refuse(Some(&user), "this account is disabled.").await;
    }

    if user.is_locked() {
        return refuse(Some(&user), "this account is locked.").await;
    }

    auth.login(&user).await?;
    session::record_login(&mut user, &request.ip().to_string()).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

async fn usable_settings() -> laravel::Result<MicrosoftSettings> {
    let settings = MicrosoftSettings::load().await?;
    laravel::abort_unless(settings.is_usable(), 404)?;

    Ok(settings)
}

async fn provision(email: &str, name: Option<&str>, id: &str, settings: &MicrosoftSettings) -> laravel::Result<User> {
    let user = create!(User {
        name: name.unwrap_or(email),
        email,
        email_verified_at: Some(laravel::now().timestamp()),
        password: laravel::str::random(64),
        auth_source: "microsoft",
        external_id: Some(id),
    })
    .await?;

    if let Some(role) = settings.default_role_id
        && Role::find(role).await?.is_some()
    {
        user.roles().attach(role).await?;
    }

    LogEntry::activity_with(
        None,
        "user.provisioned",
        format!("Created {email} from Microsoft 365"),
        json!({ "user_id": user.id, "source": "microsoft" }),
    )
    .await?;

    Ok(user)
}

async fn refuse(user: Option<&User>, reason: &str) -> laravel::Result<Redirect> {
    LogEntry::activity_warning(user, "auth.sso_refused", format!("Microsoft sign-in refused: {reason}")).await?;

    Ok(Redirect::to("/login").with("status", format!("Microsoft sign-in failed: {reason}")))
}
