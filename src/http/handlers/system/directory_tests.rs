use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;

use crate::directory;
use crate::models::{LdapSettings, LogEntry, SettingsGroup, User};

/// Tests the saved directory settings against the server.
pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let settings = LdapSettings::load().await?;

    let message = match directory::test(&settings).await {
        Ok(message) => message,
        Err(error) => format!("Connection failed: {error}"),
    };

    LogEntry::activity(Some(&user), "settings.directory_tested", message.clone()).await?;
    inertia::flash("directoryTest", message)?;

    Ok(Redirect::back())
}
