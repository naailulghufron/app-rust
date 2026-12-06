use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

/// An external application allowed to send logs to the collector API.
#[model(route_key = "uuid")]
pub struct LogSource {
    pub id: u64,
    /// Random public ID used in URLs instead of `id`.
    #[default]
    pub uuid: Uuid,
    pub name: String,
    pub description: Option<String>,
    #[serde(skip)]
    pub api_key_hash: String,
    pub last_seen_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl LogSource {
    /// Creates the source and returns its plain API key, which is only ever shown once.
    pub async fn register(name: &str, description: Option<&str>) -> laravel::Result<(LogSource, String)> {
        let key = format!("lgk_{}", laravel::str::random(40));
        let source = create!(LogSource {
            name,
            description,
            api_key_hash: Self::hash(&key)
        })
        .await?;

        Ok((source, key))
    }

    pub async fn find_by_key(key: &str) -> laravel::Result<Option<LogSource>> {
        LogSource::first_where(LogSource::api_key_hash.eq(Self::hash(key))).await
    }

    fn hash(key: &str) -> String {
        hex::encode(Sha256::digest(key))
    }
}
