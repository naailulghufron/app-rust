use laravel::model::{create, model};
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::User;

pub const LEVELS: [&str; 8] = [
    "debug",
    "info",
    "notice",
    "warning",
    "error",
    "critical",
    "alert",
    "emergency",
];

/// The channel for actions users take inside this application.
pub const ACTIVITY: &str = "activity";

#[model]
pub struct LogEntry {
    pub id: u64,
    pub log_source_id: Option<u64>,
    pub user_id: Option<u64>,
    pub level: String,
    pub channel: String,
    pub event: Option<String>,
    pub message: String,
    pub context: Option<Value>,
    pub ip_address: Option<String>,
    pub logged_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl LogEntry {
    /// Records a user action in the activity log, like Spatie's `activity()->log(..)`.
    pub async fn activity(user: Option<&User>, event: &str, message: impl Into<String>) -> laravel::Result<()> {
        Self::record(user, "info", event, message.into(), None).await
    }

    pub async fn activity_warning(user: Option<&User>, event: &str, message: impl Into<String>) -> laravel::Result<()> {
        Self::record(user, "warning", event, message.into(), None).await
    }

    pub async fn activity_with(
        user: Option<&User>,
        event: &str,
        message: impl Into<String>,
        context: Value,
    ) -> laravel::Result<()> {
        Self::record(user, "info", event, message.into(), Some(context)).await
    }

    async fn record(
        user: Option<&User>,
        level: &str,
        event: &str,
        message: String,
        context: Option<Value>,
    ) -> laravel::Result<()> {
        create!(LogEntry {
            log_source_id: None::<u64>,
            user_id: user.map(|user| user.id),
            level,
            channel: ACTIVITY,
            event: Some(event),
            message,
            context,
            ip_address: None::<String>,
            logged_at: laravel::now().timestamp(),
        })
        .await?;

        Ok(())
    }
}
