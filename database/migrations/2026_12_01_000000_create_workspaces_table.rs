use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workspaces", |table| {
            table.string("id").primary();
            table.string("owner").length(260).index();
            table.string("name");
            table.string("timezone");
            table.string("status");
            table.timestamps();
        })
        .await
}
