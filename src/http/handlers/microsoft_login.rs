use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{dashboard, session};
use crate::models::{LogEntry, MicrosoftSettings, Role, SettingsGroup, User};
use crate::sso;

pub async fn redirect() -> laravel::Result<Redirect> {
    ensure_enabled().await?;

    social::redirect(Provider::MICROSOFT)
}

pub async fn callback(auth: Auth<User>, request: Request) -> laravel::Result<Redirect> {
    let settings = ensure_enabled().await?;
    let profile = social::user(Provider::MICROSOFT).await?;

    // Trust the address when Microsoft verified it, or when only our own tenant can sign in.
    let email = profile
        .verified_email()
        .or_else(|| {
            sso::microsoft_single_tenant()
                .then_some(profile.email.as_ref().map(|email| email.address.as_str()))
                .flatten()
        })
        .map(str::to_lowercase);

    let Some(email) = email else {
        return refuse(None, "Microsoft did not confirm your email address.").await;
    };

    if !settings.allows(&email) {
        return refuse(None, &format!("{email} is not in an allowed domain.")).await;
    }

    let mut user = match User::first_where(User::email.eq(&email)).await? {
        Some(user) => user,
        None if settings.auto_create => provision(&email, profile.name.as_deref(), &profile.id, &settings).await?,
        None => return refuse(None, &format!("{email} has no account in this application.")).await,
    };

    if !user.is_active {
        return refuse(Some(&user), "This account is disabled.").await;
    }

    if user.is_locked() {
        return refuse(Some(&user), "This account is locked.").await;
    }

    auth.login(&user).await?;
    session::record_login(&mut user, &request.ip().to_string()).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

async fn ensure_enabled() -> laravel::Result<MicrosoftSettings> {
    let settings = MicrosoftSettings::load().await?;
    laravel::abort_unless(settings.enabled && sso::microsoft_configured(), 404)?;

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

    Ok(Redirect::to("/login").with("status", format!("Microsoft sign-in refused: {reason}")))
}
