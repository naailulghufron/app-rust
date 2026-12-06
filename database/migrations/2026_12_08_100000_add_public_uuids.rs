use laravel::db::AnyTransaction;
use laravel::db::sqlx::AssertSqlSafe;

/// Tables whose records appear in URLs. They get a random public UUID, so links don't reveal
/// sequential IDs (how many records exist, or which ones to try next). Numeric IDs stay internal.
const TABLES: [&str; 7] = [
    "users",
    "roles",
    "attachments",
    "comments",
    "favorites",
    "notifications",
    "log_sources",
];

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for table in TABLES {
        // Table names come from the constant above, never from input. A volatile default is
        // evaluated per row, so existing rows each get their own UUID.
        tx.query(AssertSqlSafe(format!(
            "ALTER TABLE {table} ADD COLUMN uuid uuid NOT NULL DEFAULT gen_random_uuid()"
        )))
        .statement()
        .await?;
        tx.query(AssertSqlSafe(format!("CREATE UNIQUE INDEX {table}_uuid_unique ON {table} (uuid)")))
            .statement()
            .await?;
    }

    // Saved favorites still point at numeric URLs like `/users/28/edit`.
    for table in ["users", "roles"] {
        tx.query(AssertSqlSafe(format!(
            "UPDATE favorites f SET url = regexp_replace(f.url, '^/{table}/[0-9]+', '/{table}/' || r.uuid) \
             FROM {table} r WHERE f.url ~ ('^/{table}/' || r.id || '(/|$|\\?)')"
        )))
        .statement()
        .await?;
    }

    Ok(())
}
