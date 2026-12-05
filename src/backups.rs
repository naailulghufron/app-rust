//! Database backups as gzipped JSON, made and restored inside the app so no `pg_dump` is needed.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use laravel::crypt;
use laravel::db::{
    self,
    sqlx::{self, AssertSqlSafe, Connection, Postgres, Row},
};
use laravel::storage;
use laravel::stream::TryStreamExt;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

pub const DIRECTORY: &str = "backups";
const FORMAT_VERSION: u32 = 1;
const MAX_SIZE: u64 = 512 * 1024 * 1024;

/// Framework tables holding transient state; restoring them would only cause trouble.
const SKIPPED_TABLES: &[&str] = &[
    "cache",
    "cache_locks",
    "failed_jobs",
    "job_batch_jobs",
    "job_batches",
    "jobs",
    "migrations",
    "sessions",
];

#[derive(Serialize)]
pub struct BackupFile {
    pub name: String,
    pub size: u64,
    pub created_at: Option<laravel::time::Timestamp>,
}

#[derive(Serialize, Deserialize)]
struct Header {
    version: u32,
    created_at: laravel::time::Timestamp,
    migrations: Vec<String>,
}

#[derive(Serialize)]
struct Dump<'a> {
    #[serde(flatten)]
    header: Header,
    tables: BTreeMap<&'a str, &'a RawValue>,
}

#[derive(Deserialize)]
struct Archive {
    #[serde(flatten)]
    header: Header,
    tables: BTreeMap<String, Box<RawValue>>,
}

/// Accepts encrypted backups and, for older files, plain gzip.
fn decrypt(bytes: &[u8]) -> laravel::Result<Vec<u8>> {
    if bytes.starts_with(&[0x1f, 0x8b]) {
        return Ok(bytes.to_vec());
    }

    let text = std::str::from_utf8(bytes).map_err(|_| laravel::Error::msg("The file is not a valid backup."))?;
    let encoded = crypt::decrypt_string(text.trim())
        .map_err(|_| laravel::Error::msg("This backup can't be decrypted. It was made with a different APP_KEY."))?;

    BASE64
        .decode(encoded)
        .map_err(|_| laravel::Error::msg("The file is not a valid backup."))
}

pub fn is_valid_name(name: &str) -> bool {
    name.ends_with(".json.gz")
        && name.len() <= 100
        && name
            .chars()
            .all(|char| char.is_ascii_alphanumeric() || matches!(char, '-' | '_' | '.'))
        && !name.starts_with('.')
}

pub fn path(name: &str) -> String {
    format!("{DIRECTORY}/{name}")
}

pub async fn list() -> laravel::Result<Vec<BackupFile>> {
    let paths: Vec<String> = storage::files(DIRECTORY)?.try_collect().await?;
    let mut backups = Vec::new();

    for path in paths {
        let name = path.trim_start_matches(&format!("{DIRECTORY}/")).to_string();
        if !is_valid_name(&name) {
            continue;
        }
        let metadata = storage::metadata(&path).await?;
        backups.push(BackupFile {
            name,
            size: metadata.size,
            created_at: metadata.last_modified.and_then(|at| at.try_into().ok()),
        });
    }

    backups.sort_by(|a, b| b.name.cmp(&a.name));
    Ok(backups)
}

// Every dynamic statement below interpolates only table names read from
// information_schema, always passed through `quote`.

/// Dumps every application table and stores the archive, returning its file name.
pub async fn create() -> laravel::Result<String> {
    let connection = db::default_connection_for::<Postgres>()?;
    let mut native = connection.acquire().await?;

    let tables = application_tables(&mut native).await?;
    let mut dumps = Vec::with_capacity(tables.len());
    for table in &tables {
        let sql = format!(
            r#"SELECT COALESCE(json_agg(t), '[]'::json)::text FROM {} t"#,
            quote(table)
        );
        let rows: String = sqlx::query_scalar(AssertSqlSafe(sql)).fetch_one(&mut *native).await?;
        dumps.push((table.as_str(), RawValue::from_string(rows)?));
    }

    let migrations: Vec<String> = sqlx::query_scalar("SELECT migration FROM migrations ORDER BY id")
        .fetch_all(&mut *native)
        .await?;
    drop(native);

    let now = laravel::now().timestamp();
    let dump = Dump {
        header: Header {
            version: FORMAT_VERSION,
            created_at: now,
            migrations,
        },
        tables: dumps.iter().map(|(name, rows)| (*name, rows.as_ref())).collect(),
    };

    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    serde_json::to_writer(&mut encoder, &dump)?;
    let compressed = encoder.finish()?;
    // ISO 27001 A.8.13 / A.8.24: backups hold password hashes and personal data, so encrypt them at rest.
    let bytes = crypt::encrypt_string(&BASE64.encode(compressed))?;

    let name = format!("backup-{}.json.gz", now.strftime("%Y%m%d-%H%M%S"));
    storage::put(&path(&name), bytes).await?;

    Ok(name)
}

/// Replaces all application data with the archive's contents in one transaction.
pub async fn restore(name: &str) -> laravel::Result<()> {
    let compressed = decrypt(&storage::get_with_limit(&path(name), MAX_SIZE).await?)?;
    let mut json = String::new();
    GzDecoder::new(compressed.as_slice())
        .read_to_string(&mut json)
        .map_err(|_| laravel::Error::msg("The file is not a valid gzip backup."))?;
    let archive: Archive =
        serde_json::from_str(&json).map_err(|_| laravel::Error::msg("The file is not a valid backup."))?;

    if archive.header.version != FORMAT_VERSION {
        return Err(laravel::Error::msg("This backup was made by an unsupported version."));
    }

    let connection = db::default_connection_for::<Postgres>()?;
    let mut native = connection.acquire().await?;

    let applied: BTreeSet<String> = sqlx::query_scalar("SELECT migration FROM migrations")
        .fetch_all(&mut *native)
        .await?
        .into_iter()
        .collect();
    if let Some(missing) = archive
        .header
        .migrations
        .iter()
        .find(|migration| !applied.contains(*migration))
    {
        return Err(laravel::Error::msg(format!(
            "This backup needs migration `{missing}`, which this app hasn't run. Deploy and migrate first."
        )));
    }

    let tables = application_tables(&mut native).await?;
    let order = insert_order(&mut native, &tables).await?;
    let sequenced: BTreeSet<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.columns
         WHERE table_schema = current_schema() AND column_name = 'id' AND column_default LIKE 'nextval%'",
    )
    .fetch_all(&mut *native)
    .await?
    .into_iter()
    .collect();

    let mut tx = native.begin().await?;

    let all = tables.iter().map(|table| quote(table)).collect::<Vec<_>>().join(", ");
    sqlx::query(AssertSqlSafe(format!("TRUNCATE {all} RESTART IDENTITY CASCADE")))
        .execute(&mut *tx)
        .await?;

    for table in &order {
        let Some(rows) = archive.tables.get(table) else {
            continue;
        };
        let quoted = quote(table);
        sqlx::query(AssertSqlSafe(format!(
            "INSERT INTO {quoted} SELECT * FROM json_populate_recordset(NULL::{quoted}, $1::json)"
        )))
        .bind(rows.get())
        .execute(&mut *tx)
        .await?;

        if sequenced.contains(table) {
            sqlx::query(AssertSqlSafe(format!(
                "SELECT setval(pg_get_serial_sequence($1, 'id'), COALESCE(MAX(id), 1), MAX(id) IS NOT NULL) FROM {quoted}"
            )))
            .bind(quoted.as_str())
            .execute(&mut *tx)
            .await?;
        }
    }

    tx.commit().await?;

    Ok(())
}

/// Deletes the oldest backups so at most `keep` remain.
pub async fn prune(keep: usize) -> laravel::Result<()> {
    for backup in list().await?.into_iter().skip(keep) {
        storage::delete(&path(&backup.name)).await?;
    }

    Ok(())
}

async fn application_tables(native: &mut sqlx::PgConnection) -> laravel::Result<Vec<String>> {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.tables
         WHERE table_schema = current_schema() AND table_type = 'BASE TABLE' ORDER BY table_name",
    )
    .fetch_all(&mut *native)
    .await?;

    Ok(tables
        .into_iter()
        .filter(|table| !SKIPPED_TABLES.contains(&table.as_str()))
        .collect())
}

/// Orders tables so every table comes after the tables its foreign keys point to.
async fn insert_order(native: &mut sqlx::PgConnection, tables: &[String]) -> laravel::Result<Vec<String>> {
    let edges = sqlx::query(
        "SELECT tc.table_name::text AS child, ccu.table_name::text AS parent
         FROM information_schema.table_constraints tc
         JOIN information_schema.constraint_column_usage ccu
           ON tc.constraint_name = ccu.constraint_name AND tc.table_schema = ccu.table_schema
         WHERE tc.constraint_type = 'FOREIGN KEY' AND tc.table_schema = current_schema()",
    )
    .fetch_all(&mut *native)
    .await?;

    let mut parents: BTreeMap<&str, BTreeSet<String>> =
        tables.iter().map(|table| (table.as_str(), BTreeSet::new())).collect();
    for edge in &edges {
        let (child, parent): (String, String) = (edge.try_get("child")?, edge.try_get("parent")?);
        if child != parent
            && let Some(set) = parents.get_mut(child.as_str())
        {
            set.insert(parent);
        }
    }

    let mut order: Vec<String> = Vec::new();
    while order.len() < tables.len() {
        let ready: Vec<&str> = parents
            .iter()
            .filter(|(table, deps)| {
                !order.iter().any(|done| done == *table)
                    && deps.iter().all(|dep| order.contains(dep) || !tables.contains(dep))
            })
            .map(|(table, _)| *table)
            .collect();

        if ready.is_empty() {
            return Err(laravel::Error::msg(
                "Circular foreign keys; cannot determine restore order.",
            ));
        }
        order.extend(ready.into_iter().map(String::from));
    }

    Ok(order)
}

fn quote(identifier: &str) -> String {
    format!("\"{}\"", identifier.replace('"', "\"\""))
}
