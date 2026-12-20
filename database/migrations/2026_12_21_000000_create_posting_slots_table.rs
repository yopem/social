use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posting_slots", |table| {
            table.string("id").primary();
            table.string("workspace_id");
            table
                .foreign(["workspace_id"])
                .references("workspaces", ["id"])
                .cascade_on_delete();
            table.big_integer("weekday");
            table.string("time").length(5);
            table.string("status");
            table.timestamps();
        })
        .await?;
    tx.query("CREATE UNIQUE INDEX posting_slots_live_time_unique ON posting_slots (workspace_id, weekday, time) WHERE status <> 'in_trash'")
        .statement()
        .await?;
    Ok(())
}
