use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("attachments", |table| {
            table.id();
            table.string("record_type").length(40);
            table.big_integer("record_id");
            table.string("name");
            table.string("file_name");
            table.string("path");
            table.string("mime_type").length(150).nullable();
            table.big_integer("size");
            table.foreign_id("uploaded_by").nullable().references("users").null_on_delete();
            table.timestamps();

            table.index(["record_type", "record_id"]);
        })
        .await?;

    tx.schema()
        .create("comments", |table| {
            table.id();
            table.string("record_type").length(40);
            table.big_integer("record_id");
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.text("body");
            table.timestamps();

            table.index(["record_type", "record_id"]);
        })
        .await
}
