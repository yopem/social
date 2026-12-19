use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("post_shares", |table| {
            table.string("id").primary();
            table.string("post_id");
            table
                .foreign(["post_id"])
                .references("posts", ["id"])
                .cascade_on_delete();
            table.timestamps();
            table.index(["post_id", "id"]);
        })
        .await
}
