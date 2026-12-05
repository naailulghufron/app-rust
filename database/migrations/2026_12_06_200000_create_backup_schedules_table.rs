use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("backup_schedules", |table| {
            table.id();
            table.boolean("enabled").default(false);
            table.string("frequency").length(16).default("daily");
            table.small_integer("hour").default(1);
            table.small_integer("minute").default(0);
            table.small_integer("weekday").default(0);
            table.integer("keep").default(14);
            table.timestamp("last_run_at").nullable();
            table.string("last_status").length(16).nullable();
            table.text("last_error").nullable();
            table.timestamps();
        })
        .await
}
