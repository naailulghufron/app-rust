use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("is_active").default(true);
            table.boolean("must_change_password").default(false);
            table.integer("failed_login_attempts").default(0);
            table.timestamp("locked_until").nullable();
            table.timestamp("last_login_at").nullable();
            table.string("last_login_ip").length(45).nullable();
            table.timestamp("password_changed_at").nullable();
        })
        .await?;

    tx.schema()
        .alter("log_entries", |table| {
            table.string("prev_hash").length(64).nullable();
            table.string("hash").length(64).nullable();
        })
        .await
}
