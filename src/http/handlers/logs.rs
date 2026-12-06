use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::models::{ACTIVITY, LEVELS, LogEntry, LogSource, User};

#[laravel::query]
#[derive(Serialize)]
pub struct LogFilters {
    /// `activity` for this app's activity log, or a log source ID.
    #[default]
    source: String,
    #[default]
    level: String,
    #[default]
    #[validate(max_length(200))]
    search: String,
    #[default]
    user: String,
    #[default]
    from: String,
    #[default]
    to: String,
}

pub async fn index(Query(filters): Query<LogFilters>) -> laravel::Result<Page> {
    let mut entries = LogEntry::query()
        .order_by(LogEntry::logged_at.desc())
        .order_by(LogEntry::id.desc());

    if filters.source == ACTIVITY {
        entries = entries.filter(LogEntry::log_source_id.is_null());
    } else if let Ok(id) = filters.source.parse::<u64>() {
        entries = entries.filter(LogEntry::log_source_id.eq(id));
    }

    if LEVELS.contains(&filters.level.as_str()) {
        entries = entries.filter(LogEntry::level.eq(filters.level.as_str()));
    }

    // Links from a user's page pass their public UUID; the filter box passes the internal ID.
    let user_id = match filters.user.parse::<laravel::str::Uuid>() {
        Ok(uuid) => Some(User::first_where(User::uuid.eq(uuid)).await?.map_or(0, |user| user.id)),
        Err(_) => filters.user.parse::<u64>().ok(),
    };
    if let Some(id) = user_id {
        entries = entries.filter(LogEntry::user_id.eq(id));
    }

    if !filters.search.is_empty() {
        let term = format!("%{}%", filters.search);
        entries = entries.filter(LogEntry::message.like(&term) | LogEntry::event.like(&term));
    }

    if let Ok(from) = filters.from.parse::<Date>() {
        entries = entries.filter(LogEntry::logged_at.ge(from.at(0, 0, 0, 0).in_tz("UTC")?.timestamp()));
    }

    if let Ok(to) = filters.to.parse::<Date>() {
        let end = to.at(0, 0, 0, 0).in_tz("UTC")?.timestamp().plus(1.days());
        entries = entries.filter(LogEntry::logged_at.lt(end));
    }

    let entries = entries.paginate(50).await?.with_query_string();

    let user_ids: Vec<u64> = entries.items().iter().filter_map(|entry| entry.user_id).collect();
    let users: Vec<User> = User::query().filter(User::id.is_in(user_ids)).get().await?;
    let user_names: std::collections::HashMap<u64, String> =
        users.into_iter().map(|user| (user.id, user.name)).collect();

    let sources = LogSource::query().order_by(LogSource::name).get().await?;

    Ok(inertia::render(
        "Logs/Index",
        props! { entries, filters, sources, userNames => user_names, levels => LEVELS },
    ))
}
