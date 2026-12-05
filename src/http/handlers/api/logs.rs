use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::models::{LogEntry, LogSource, NewLogEntry};

#[laravel::input]
#[validate(anyone)]
pub struct IngestLogs {
    #[validate(bail, required, min_items(1), max_items(500))]
    logs: Vec<IncomingLog>,
}

#[laravel::input]
pub struct IncomingLog {
    #[transform(lowercase)]
    #[validate(
        required,
        one_of("debug", "info", "notice", "warning", "error", "critical", "alert", "emergency")
    )]
    level: String,
    #[validate(required, max_length(10000))]
    message: String,
    #[validate(max_length(100))]
    channel: Option<String>,
    #[validate(max_length(100))]
    event: Option<String>,
    context: Option<Value>,
    timestamp: Option<Timestamp>,
}

/// Receives a batch of logs from an external application authenticated by its API key.
pub async fn store(request: Request) -> laravel::Result<Response> {
    let Some(mut source) = (match request.bearer_token() {
        Some(key) => LogSource::find_by_key(key).await?,
        None => None,
    }) else {
        return Ok((StatusCode::UNAUTHORIZED, Json(json!({ "message": "Invalid API key." }))).into_response());
    };

    let ip = request.ip().to_string();
    let input: IngestLogs = request.validate().await?;
    let now = laravel::now().timestamp();
    let count = input.logs.len();

    let entries = input
        .logs
        .into_iter()
        .map(|log| NewLogEntry {
            log_source_id: Some(source.id),
            user_id: None,
            level: log.level,
            channel: log.channel.unwrap_or_else(|| "app".into()),
            event: log.event,
            message: log.message,
            context: log.context,
            ip_address: Some(ip.clone()),
            logged_at: log.timestamp.unwrap_or(now),
        })
        .collect();

    LogEntry::append(entries).await?;
    update!(source {
        last_seen_at: Some(now)
    })
    .await?;

    Ok((StatusCode::ACCEPTED, Json(json!({ "accepted": count }))).into_response())
}
