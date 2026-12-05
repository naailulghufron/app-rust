use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::inertia;
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::invalid;

use crate::backups;
use crate::http::handlers::backups as routes;
use crate::models::{LogEntry, User};

#[laravel::input]
#[validate(authenticated)]
pub struct RestoreBackup {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(name): Params<String>,
    Valid(_): Valid<RestoreBackup>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(
        backups::is_valid_name(&name) && storage::exists(&backups::path(&name)).await?,
        404,
    )?;

    if let Err(error) = backups::restore(&name).await {
        invalid!(password => format!("Restore failed, nothing was changed: {error}"));
    }

    // The log table was just replaced, so this entry lands in the restored data.
    LogEntry::activity_warning(Some(&user), "backup.restored", format!("Restored backup {name}")).await?;
    inertia::flash("toast", format!("Restored {name}."))?;

    Ok(redirect!(routes::index))
}
