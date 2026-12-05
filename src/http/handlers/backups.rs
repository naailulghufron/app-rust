use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use crate::backups;
use crate::http::handlers::backups as routes;
use crate::models::{BackupSchedule, LogEntry, User};

pub async fn index() -> laravel::Result<Page> {
    let schedule = BackupSchedule::current().await?;
    let next_run = schedule.next_run(laravel::now().timestamp());

    Ok(inertia::render(
        "Backups/Index",
        props! { backups => backups::list().await?, schedule, nextRun => next_run },
    ))
}

pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let name = backups::create().await?;

    LogEntry::activity(Some(&user), "backup.created", format!("Created backup {name}")).await?;
    inertia::flash("toast", format!("Backup {name} created."))?;

    Ok(redirect!(routes::index))
}

pub async fn show(Params(name): Params<String>) -> laravel::Result<FileResponse> {
    laravel::abort_unless(backups::is_valid_name(&name), 404)?;

    Ok(storage::download(&backups::path(&name))?.name(&name))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(name): Params<String>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(backups::is_valid_name(&name), 404)?;

    storage::delete(&backups::path(&name)).await?;

    LogEntry::activity_warning(Some(&user), "backup.deleted", format!("Deleted backup {name}")).await?;
    inertia::flash("toast", "Backup deleted.")?;

    Ok(redirect!(routes::index))
}
