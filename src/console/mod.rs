mod inspire;

use laravel::prelude::*;
use laravel::schedule::{self, Schedule};

use crate::models::LogEntry;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(prune_logs).daily();
}

/// Keeps the log table bounded; `LOG_RETENTION_DAYS` overrides the 30-day default.
async fn prune_logs() -> laravel::Result<()> {
    let days: i64 = std::env::var("LOG_RETENTION_DAYS")
        .ok()
        .and_then(|days| days.parse().ok())
        .unwrap_or(30);
    let cutoff = laravel::now().minus(days.days()).timestamp();

    LogEntry::query()
        .filter(LogEntry::logged_at.lt(cutoff))
        .delete()
        .await?;

    Ok(())
}
