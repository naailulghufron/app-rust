use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;

use crate::mailer;
use crate::models::{LogEntry, MailSettings, SettingsGroup, User};

/// Sends a test email to the signed-in administrator right away, so problems show on the page.
pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let settings = MailSettings::load().await?;

    let result = mailer::send(
        &settings,
        &user.email,
        &user.name,
        "Test email",
        "This is a test email. If you can read it, outgoing email is set up correctly.",
        Some("/system/mail"),
    )
    .await;

    let message = match result {
        Ok(()) => format!("Test email sent to {}.", user.email),
        Err(error) => format!("Sending failed: {error}"),
    };

    LogEntry::activity(Some(&user), "settings.mail_tested", message.clone()).await?;
    inertia::flash("mailTest", message)?;

    Ok(Redirect::back())
}
