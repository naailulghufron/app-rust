use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::logs;
use crate::models::{ChainStatus, LogEntry, User};

pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let message = match LogEntry::verify_chain().await? {
        ChainStatus::Intact { checked } => format!("Audit log intact: {checked} entries verified."),
        ChainStatus::Broken { entry_id, .. } => {
            LogEntry::activity_warning(
                Some(&user),
                "logs.tampered",
                format!("Audit log hash chain broken at entry #{entry_id}"),
            )
            .await?;
            format!("Audit log ALTERED at entry #{entry_id}.")
        }
    };

    inertia::flash("toast", message)?;

    Ok(redirect!(logs::index))
}
