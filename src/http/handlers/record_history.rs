use laravel::auth::Authenticated;
use laravel::db;
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::{Value, json};

use crate::models::{LogEntry, User};
use crate::records;

/// The audit trail of one record, built from activity-log entries that point at it.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Params((kind, uuid)): Params<(String, Uuid)>,
) -> laravel::Result<Json<Value>> {
    let (record, id) = records::resolve(&user, &kind, uuid, false).await?;

    let entries = LogEntry::query()
        .filter(db::col(format!("context->{}", record.context_key())).eq(id as i64))
        .order_by(LogEntry::id.desc())
        .limit(100)
        .get()
        .await?;

    let mut rows = Vec::with_capacity(entries.len());
    for entry in entries {
        let actor = match entry.user_id {
            Some(actor) => User::find(actor).await?.map(|actor| actor.name),
            None => None,
        };
        rows.push(json!({
            "id": entry.id,
            "event": entry.event,
            "level": entry.level,
            "message": entry.message,
            "actor": actor,
            "at": entry.logged_at,
        }));
    }

    Ok(Json(json!({ "data": rows })))
}
