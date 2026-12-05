use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::backups;
use crate::models::{BackupSchedule, LogEntry, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSchedule {
    #[serde(default)]
    enabled: bool,
    #[validate(required, one_of("hourly", "daily", "weekly"))]
    frequency: String,
    #[validate(required, min_value(0), max_value(23))]
    hour: i16,
    #[validate(required, min_value(0), max_value(59))]
    minute: i16,
    #[validate(required, min_value(0), max_value(6))]
    weekday: i16,
    #[validate(required, min_value(1), max_value(365))]
    keep: i32,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpdateSchedule>,
) -> laravel::Result<Redirect> {
    let mut schedule = BackupSchedule::current().await?;

    update!(schedule {
        enabled: form.enabled,
        frequency: &form.frequency,
        hour: form.hour,
        minute: form.minute,
        weekday: form.weekday,
        keep: form.keep,
        updated_at: laravel::now().timestamp(),
    })
    .await?;

    LogEntry::activity_with(
        Some(&user),
        "backup.schedule_updated",
        if form.enabled { "Updated backup schedule" } else { "Disabled backup schedule" },
        json!({ "frequency": form.frequency, "hour": form.hour, "minute": form.minute, "weekday": form.weekday, "keep": form.keep }),
    )
    .await?;

    inertia::flash("toast", "Backup schedule saved.")?;

    Ok(redirect!(backups::index))
}
