mod backup;
mod inspire;
mod logs;

use laravel::prelude::*;
use laravel::schedule::{self, Schedule};

use crate::backups;
use crate::models::{
    BackupSchedule, ChainStatus, LogEntry, MicrosoftSettings, Notice, SecuritySettings, SettingsGroup, notify,
    users_with_permission,
};
use laravel::model::update;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(prune_logs).daily();
    schedule.call(verify_logs).daily_at("02:00");
    schedule.call(check_microsoft_secret).daily_at("08:00");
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
            notify(
                &users_with_permission("backups.manage").await?,
                Notice::new(
                    "backup.failed",
                    "danger",
                    "Scheduled backup failed",
                    format!("The scheduled backup failed: {error}"),
                )
                .url("/backups"),
            )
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
        notify(
            &users_with_permission("settings.manage").await?,
            Notice::new(
                "logs.tampered",
                "danger",
                "Audit log integrity check failed",
                format!("Entry #{entry_id} of the audit log was changed or removed outside the application. Investigate now."),
            )
            .url("/logs"),
        )
        .await?;
    }

    Ok(())
}

/// Warns administrators two weeks before the Microsoft 365 client secret stops working.
async fn check_microsoft_secret() -> laravel::Result<()> {
    let settings = MicrosoftSettings::load().await?;
    let Some(expires) = settings
        .secret_expires_on
        .as_deref()
        .and_then(|date| date.parse::<laravel::time::civil::Date>().ok())
    else {
        return Ok(());
    };

    let days = (expires - laravel::time::today()).get_days();
    if settings.enabled && [14, 7, 3, 1, 0].contains(&days) {
        notify(
            &users_with_permission("settings.manage").await?,
            Notice::new(
                "sso.secret_expiring",
                "warning",
                "Microsoft 365 client secret expires soon",
                format!("The client secret expires on {expires} ({days} day(s)). Create a new one in Entra ID and save it here, or Microsoft sign-in will stop working."),
            )
            .url("/system/microsoft"),
        )
        .await?;
    }

    Ok(())
}

/// Keeps the log table bounded, using the retention set on System Settings → Security.
async fn prune_logs() -> laravel::Result<()> {
    let days = SecuritySettings::load().await?.log_retention_days;
    let cutoff = laravel::now().minus(days.days()).timestamp();

    LogEntry::query()
        .filter(LogEntry::logged_at.lt(cutoff))
        .delete()
        .await?;

    Ok(())
}
