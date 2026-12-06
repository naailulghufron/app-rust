use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("notifications", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("kind").length(60);
            table.string("level").length(16).default("info");
            table.string("title");
            table.text("body");
            table.string("url").nullable();
            table.timestamp("read_at").nullable();
            table.timestamps();

            table.index(["user_id", "read_at"]);
        })
        .await?;

    tx.schema()
        .alter("users", |table| {
            table.jsonb("notification_preferences").nullable();
        })
        .await
}
