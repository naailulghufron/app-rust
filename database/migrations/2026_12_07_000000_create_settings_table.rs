use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.id();
            table.string("group").length(50).unique();
            table.jsonb("value");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("users", |table| {
            table.string("auth_source").length(20).default("local");
            table.string("external_id").nullable();

            table.unique(["auth_source", "external_id"]);
        })
        .await
}
