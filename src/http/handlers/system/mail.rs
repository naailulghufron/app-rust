use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::models::{LogEntry, MailSettings, SettingsGroup, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMail {
    #[serde(default)]
    enabled: bool,
    #[validate(max_length(253))]
    host: Option<String>,
    #[validate(required, min_value(1), max_value(65535))]
    port: u16,
    #[validate(required, one_of("starttls", "tls", "none"))]
    encryption: String,
    #[validate(max_length(255))]
    username: Option<String>,
    /// Write-only: blank keeps the saved password.
    #[validate(max_length(500))]
    password: Option<String>,
    #[validate(email, max_length(255))]
    from_address: Option<String>,
    #[validate(max_length(100))]
    from_name: Option<String>,
    #[validate(required, min_value(2), max_value(60))]
    timeout_seconds: u64,
}

pub async fn edit() -> laravel::Result<Page> {
    let settings = MailSettings::load().await?;
    let has_password = settings.password.is_some();
    let mut shown = serde_json::to_value(&settings)?;
    shown["password"] = serde_json::Value::Null;

    Ok(inertia::render(
        "System/Mail",
        props! { settings => shown, hasPassword => has_password },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateMail>,
) -> laravel::Result<Redirect> {
    let mut settings = MailSettings::load().await?;

    settings.enabled = form.enabled;
    settings.host = form.host.unwrap_or_default().trim().to_string();
    settings.port = form.port;
    settings.encryption = form.encryption;
    settings.username = form.username.unwrap_or_default().trim().to_string();
    settings.from_address = form.from_address.unwrap_or_default().trim().to_lowercase();
    settings.from_name = form.from_name.unwrap_or_default().trim().to_string();
    settings.timeout_seconds = form.timeout_seconds;
    let password_changed = form.password.as_deref().is_some_and(|password| !password.is_empty());
    if let Some(password) = form.password.filter(|password| !password.is_empty()) {
        settings.set_password(&password)?;
    }

    if settings.enabled && (settings.host.is_empty() || settings.from_address.is_empty()) {
        invalid!(enabled => "Fill in the SMTP host and sender address before turning email on.");
    }

    settings.save().await?;

    LogEntry::activity_with(
        Some(&user),
        "settings.updated",
        "Updated email (SMTP) settings",
        json!({ "enabled": settings.enabled, "host": settings.host, "port": settings.port, "password_changed": password_changed }),
    )
    .await?;
    inertia::flash("toast", "Email settings saved.")?;

    Ok(Redirect::back())
}
