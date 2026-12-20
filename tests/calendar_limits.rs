use app::models::workspace::Workspace;
use laravel::db;
use laravel::testing::prelude::*;

fn auth_off() -> Application {
    app::testing::configure().with_env("AUTH_MODE", "off").create()
}

#[laravel::test(app = auth_off)]
async fn calendar_caps_the_month_and_reports_hidden_drafts(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let month = format!("/workspaces/{}/calendar?month=2024-02", workspace.id);
    let workspace_id = &workspace.id;
    db::query!("INSERT INTO posts (id, workspace_id, body, planned_date, status, revision, created_at, updated_at)
        SELECT 'draft-' || lpad(n::text, 3, '0'), {workspace_id}, 'Draft', '2024-02-01', 'draft', 1, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP FROM generate_series(1, 200) AS n")
        .insert().await?;
    app.get(&month)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("days.0.plannedDrafts", 200)
        .equals("hasMorePlannedDrafts", false);
    db::query!(
        "INSERT INTO posts (id, workspace_id, body, planned_date, status, revision, created_at, updated_at)
        VALUES ('later', {workspace_id}, 'Later', '2024-02-29', 'draft', 1, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await?;
    app.get(&month)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("days.0.plannedDrafts", 200)
        .has_count("days.28.plannedDrafts", 0)
        .equals("hasMorePlannedDrafts", true);
    Ok(())
}
