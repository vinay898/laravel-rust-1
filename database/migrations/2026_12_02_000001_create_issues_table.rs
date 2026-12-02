use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("issues", |table| {
            table.id();
            table.string("title");
            table.text("description");
            table.string("status").default("open");
            table.foreign_id("reporter_id").references("users").cascade_on_delete();
            table.foreign_id("assignee_id").nullable().references("users").null_on_delete();
            table.timestamps();

            table.index(["status"]);
            table.index(["assignee_id"]);
        })
        .await
}
