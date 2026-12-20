use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("posts", |table| {
            table.date("planned_date").nullable();
            table.index(["workspace_id", "status", "planned_date", "id"]);
        })
        .await
}
