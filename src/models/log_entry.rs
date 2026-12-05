use laravel::db;
use laravel::model::{create, model};
use laravel::stream::TryStreamExt;
use laravel::time::Timestamp;
use serde_json::Value;
use sha2::{Digest, Sha256};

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

/// Serializes writers to the log so each entry's `prev_hash` is the entry written just before it.
const CHAIN_LOCK: i64 = 27_001;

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
    pub prev_hash: Option<String>,
    pub hash: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// An entry to append; `LogEntry::append` adds the hash chain.
pub struct NewLogEntry {
    pub log_source_id: Option<u64>,
    pub user_id: Option<u64>,
    pub level: String,
    pub channel: String,
    pub event: Option<String>,
    pub message: String,
    pub context: Option<Value>,
    pub ip_address: Option<String>,
    pub logged_at: Timestamp,
}

pub enum ChainStatus {
    Intact { checked: u64 },
    Broken { checked: u64, entry_id: u64 },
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
        Self::append(vec![NewLogEntry {
            log_source_id: None,
            user_id: user.map(|user| user.id),
            level: level.into(),
            channel: ACTIVITY.into(),
            event: Some(event.into()),
            message,
            context,
            ip_address: None,
            logged_at: laravel::now().timestamp(),
        }])
        .await
    }

    /// Writes entries as links of a SHA-256 hash chain, so editing or removing one is detectable
    /// (ISO 27001 A.8.15).
    pub async fn append(entries: Vec<NewLogEntry>) -> laravel::Result<()> {
        db::transaction(async |_| {
            db::query!("SELECT pg_advisory_xact_lock({CHAIN_LOCK})")
                .select()
                .await?;

            let mut prev = LogEntry::query()
                .order_by(LogEntry::id.desc())
                .first()
                .await?
                .and_then(|last| last.hash);

            for entry in &entries {
                let hash = chain_hash(prev.as_deref(), &Fields::from(entry));
                create!(LogEntry {
                    log_source_id: entry.log_source_id,
                    user_id: entry.user_id,
                    level: &entry.level,
                    channel: &entry.channel,
                    event: entry.event.as_deref(),
                    message: &entry.message,
                    context: entry.context.clone(),
                    ip_address: entry.ip_address.as_deref(),
                    logged_at: entry.logged_at,
                    prev_hash: prev.clone(),
                    hash: Some(&hash),
                })
                .await?;
                prev = Some(hash);
            }

            Ok(())
        })
        .await
    }

    /// Recomputes every hash from the oldest kept entry onwards and reports the first mismatch.
    pub async fn verify_chain() -> laravel::Result<ChainStatus> {
        let mut entries = LogEntry::query().order_by(LogEntry::id).cursor();
        let mut expected_prev: Option<Option<String>> = None;
        let mut checked = 0;

        while let Some(entry) = entries.try_next().await? {
            // Entries written before the chain existed have no hash; the chain starts after them.
            if expected_prev.is_none() && entry.hash.is_none() {
                continue;
            }

            // The oldest kept entry starts the chain: retention may have pruned what it pointed to.
            let prev_matches = expected_prev
                .as_ref()
                .is_none_or(|expected| *expected == entry.prev_hash);
            let hash = chain_hash(entry.prev_hash.as_deref(), &Fields::from(&entry));

            if !prev_matches || entry.hash.as_deref() != Some(hash.as_str()) {
                return Ok(ChainStatus::Broken {
                    checked,
                    entry_id: entry.id,
                });
            }

            expected_prev = Some(entry.hash.clone());
            checked += 1;
        }

        Ok(ChainStatus::Intact { checked })
    }
}

struct Fields<'a> {
    log_source_id: Option<u64>,
    user_id: Option<u64>,
    level: &'a str,
    channel: &'a str,
    event: Option<&'a str>,
    message: &'a str,
    context: Option<&'a Value>,
    ip_address: Option<&'a str>,
    logged_at: Timestamp,
}

impl<'a> From<&'a NewLogEntry> for Fields<'a> {
    fn from(entry: &'a NewLogEntry) -> Self {
        Fields {
            log_source_id: entry.log_source_id,
            user_id: entry.user_id,
            level: &entry.level,
            channel: &entry.channel,
            event: entry.event.as_deref(),
            message: &entry.message,
            context: entry.context.as_ref(),
            ip_address: entry.ip_address.as_deref(),
            logged_at: entry.logged_at,
        }
    }
}

impl<'a> From<&'a LogEntry> for Fields<'a> {
    fn from(entry: &'a LogEntry) -> Self {
        Fields {
            log_source_id: entry.log_source_id,
            user_id: entry.user_id,
            level: &entry.level,
            channel: &entry.channel,
            event: entry.event.as_deref(),
            message: &entry.message,
            context: entry.context.as_ref(),
            ip_address: entry.ip_address.as_deref(),
            logged_at: entry.logged_at,
        }
    }
}

fn chain_hash(prev: Option<&str>, fields: &Fields) -> String {
    let content = serde_json::json!([
        prev,
        fields.log_source_id,
        fields.user_id,
        fields.level,
        fields.channel,
        fields.event,
        fields.message,
        fields.context.map(canonical),
        fields.ip_address,
        // The database keeps microseconds, so hash at that precision.
        fields.logged_at.as_microsecond(),
    ]);

    hex::encode(Sha256::digest(content.to_string()))
}

/// JSON with object keys sorted, because PostgreSQL's jsonb doesn't keep key order.
fn canonical(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<_> = map.keys().collect();
            keys.sort();
            Value::Object(
                keys.into_iter()
                    .map(|key| (key.clone(), canonical(&map[key])))
                    .collect(),
            )
        }
        Value::Array(items) => Value::Array(items.iter().map(canonical).collect()),
        other => other.clone(),
    }
}
