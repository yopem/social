use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("post_images", |table| {
            table.string("id").primary();
            table.string("post_id");
            table
                .foreign(["post_id"])
                .references("posts", ["id"])
                .cascade_on_delete();
            table.big_integer("position");
            table.text("alt_text");
            table.string("mime_type");
            table.binary("bytes");
            table.unique(["post_id", "position"]);
        })
        .await
}
