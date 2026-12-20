use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("dismissed_onboarding", |table| {
            table.string("workspace_id").primary();
            table
                .foreign(["workspace_id"])
                .references("workspaces", ["id"])
                .cascade_on_delete();
        })
        .await
}
