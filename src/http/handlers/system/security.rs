use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{LogEntry, SecuritySettings, SettingsGroup, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSecurity {
    #[validate(required, min_value(3), max_value(20))]
    max_failed_logins: i32,
    #[validate(required, min_value(1), max_value(1440))]
    lockout_minutes: i64,
    #[validate(required, min_value(30), max_value(3650))]
    log_retention_days: i64,
}

pub async fn edit() -> laravel::Result<Page> {
    let session_minutes: u64 = std::env::var("SESSION_LIFETIME")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(120);

    Ok(inertia::render(
        "System/Security",
        props! { settings => SecuritySettings::load().await?, sessionMinutes => session_minutes },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateSecurity>,
) -> laravel::Result<Redirect> {
    let settings = SecuritySettings {
        max_failed_logins: form.max_failed_logins,
        lockout_minutes: form.lockout_minutes,
        log_retention_days: form.log_retention_days,
    };
    settings.save().await?;

    LogEntry::activity_with(
        Some(&user),
        "settings.updated",
        "Updated security settings",
        json!(serde_json::to_value(&settings)?),
    )
    .await?;
    inertia::flash("toast", "Security settings saved.")?;

    Ok(Redirect::back())
}
