use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.string("id").primary();
            table.string("workspace_id");
            table
                .foreign(["workspace_id"])
                .references("workspaces", ["id"])
                .cascade_on_delete();
            table.text("body");
            table.string("status");
            table.big_integer("revision");
            table.timestamps();
            table.index(["workspace_id", "id"]);
        })
        .await
}
