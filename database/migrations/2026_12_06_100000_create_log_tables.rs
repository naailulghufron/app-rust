use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("log_sources", |table| {
            table.id();
            table.string("name").unique();
            table.string("description").nullable();
            table.string("api_key_hash").length(64).unique();
            table.timestamp("last_seen_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("log_entries", |table| {
            table.id();
            table.foreign_id("log_source_id").nullable().constrained().cascade_on_delete();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.string("level").length(16);
            table.string("channel").length(100);
            table.string("event").length(100).nullable();
            table.text("message");
            table.jsonb("context").nullable();
            table.string("ip_address").length(45).nullable();
            table.timestamp("logged_at");
            table.timestamps();

            table.index(["logged_at"]);
            table.index(["log_source_id", "logged_at"]);
            table.index(["level", "logged_at"]);
        })
        .await
}
