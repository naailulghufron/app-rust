mod backup;
mod inspire;
mod logs;

use laravel::prelude::*;
use laravel::schedule::{self, Schedule};

use crate::backups;
use crate::models::{BackupSchedule, ChainStatus, LogEntry};
use laravel::model::update;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(prune_logs).daily();
    schedule.call(verify_logs).daily_at("02:00");
    schedule.call(scheduled_backup).every_minute();
}

/// Runs the backup configured on the Backups page whenever its slot comes due.
async fn scheduled_backup() -> laravel::Result<()> {
    let mut schedule = BackupSchedule::current().await?;
    let now = laravel::now().timestamp();

    if !schedule.is_due(now) {
        return Ok(());
    }

    // Mark the run first so a slow or failing backup isn't retried every minute.
    update!(schedule { last_run_at: Some(now) }).await?;

    let result = async {
        let name = backups::create().await?;
        backups::prune(schedule.keep.max(1) as usize).await?;
        Ok::<_, laravel::Error>(name)
    }
    .await;

    match result {
        Ok(name) => {
            update!(schedule {
                last_status: Some("success"),
                last_error: None::<String>
            })
            .await?;
            LogEntry::activity(None, "backup.scheduled", format!("Scheduled backup {name} created")).await
        }
        Err(error) => {
            update!(schedule {
                last_status: Some("failed"),
                last_error: Some(error.to_string())
            })
            .await?;
            LogEntry::activity_warning(
                None,
                "backup.scheduled_failed",
                format!("Scheduled backup failed: {error}"),
            )
            .await
        }
    }
}

/// Raises a critical entry if someone tampered with the audit log (ISO 27001 A.8.15).
async fn verify_logs() -> laravel::Result<()> {
    if let ChainStatus::Broken { entry_id, .. } = LogEntry::verify_chain().await? {
        tracing::error!(entry_id, "audit log hash chain broken");
        LogEntry::activity_warning(
            None,
            "logs.tampered",
            format!("Audit log hash chain broken at entry #{entry_id}"),
        )
        .await?;
    }

    Ok(())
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
