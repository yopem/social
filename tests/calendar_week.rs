use app::models::{post::Post, workspace::Workspace};
use laravel::db;
use laravel::testing::prelude::*;

fn auth_off() -> Application {
    app::testing::configure().with_env("AUTH_MODE", "off").create()
}

fn auth_on() -> Application {
    app::testing::configure()
        .with_envs([
            ("AUTH_MODE", "true"),
            ("APP_URL", "http://localhost:8011"),
            ("TINYAUTH_OIDC_CLIENTS_SOCIAL_CLIENTID", "social-test"),
            ("TINYAUTH_OIDC_CLIENTS_SOCIAL_CLIENTSECRET", "test-secret"),
            ("TINYAUTH_OIDC_REDIRECTURI", "http://localhost:8011/auth/callback"),
        ])
        .create()
}

#[laravel::test(app = auth_on)]
async fn weekly_calendar_requires_workspace_access(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .with_session(json!({"yopem_subject": "owner"}))
        .form([("name", "Private"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let url = format!("/workspaces/{}/calendar?week=2024-02-25", workspace.id);
    app.get(&url).await.assert_redirect_to("/auth/login");
    app.get(&url)
        .with_session(json!({"yopem_subject": "other"}))
        .await
        .assert_not_found();
    app.get(&url)
        .with_session(json!({"yopem_subject": "owner"}))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test(app = auth_off)]
async fn weekly_calendar_validates_dates_and_preserves_monthly_default(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let base = format!("/workspaces/{}/calendar", workspace.id);
    for week in [
        "",
        "2024-2-25",
        "2024-02-30",
        "0000-01-02",
        "2024-02-26",
        "%202024-02-25",
        "2024-02-25&week=2024-03-03",
        "2024-02-25&month=",
        "2024-02-25&month=2024-02",
        "9999-12-26",
    ] {
        app.get(format!("{base}?week={week}"))
            .header("Accept", "application/json")
            .await
            .assert_status(422);
    }
    app.get(format!("{base}?month=2024-02"))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("month", "2024-02")
        .has_count("days", 29);
    app.get(format!("{base}?week=2024-02-25"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("calendar")
        .equals("week", "2024-02-25")
        .has_count("days", 7)
        .equals("days.0.date", "2024-02-25")
        .equals("days.6.date", "2024-03-02")
        .equals("previousWeek", "2024-02-18")
        .equals("nextWeek", "2024-03-03");
    app.get(format!("{base}?week=0001-01-07"))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("previousWeek", json!(null));
    app.get(format!("{base}?week=9999-12-19"))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("nextWeek", json!(null));
    Ok(())
}

#[laravel::test(app = auth_off)]
async fn weekly_calendar_scopes_slots_and_planned_drafts(app: Application) -> laravel::Result<()> {
    for name in ["Studio", "Other"] {
        app.post("/workspaces")
            .form([("name", name), ("timezone", "UTC")])
            .await;
    }
    let workspace = Workspace::query()
        .filter(Workspace::name.eq("Studio"))
        .first()
        .await?
        .expect("workspace");
    let other = Workspace::query()
        .filter(Workspace::name.eq("Other"))
        .first()
        .await?
        .expect("workspace");
    let slots = format!("/workspaces/{}/slots", workspace.id);
    for (weekday, time, status) in [
        ("0", "09:00", "active"),
        ("6", "10:00", "active"),
        ("0", "11:00", "draft"),
    ] {
        app.post(&slots)
            .form([("weekday", weekday), ("time", time), ("status", status)])
            .await
            .assert_redirect_to(&slots);
    }
    let other_slots = format!("/workspaces/{}/slots", other.id);
    app.post(&other_slots)
        .form([("weekday", "0"), ("time", "12:00"), ("status", "active")])
        .await;
    for (owner, body, date) in [
        (&workspace, "Inside", "2024-03-02"),
        (&workspace, "Outside", "2024-03-03"),
        (&other, "Foreign", "2024-03-02"),
    ] {
        let list = format!("/workspaces/{}/posts", owner.id);
        app.post(&list).form([("body", body)]).await;
        let post = Post::query().filter(Post::body.eq(body)).first().await?.expect("post");
        app.patch(format!("{list}/{}/plan", post.id))
            .json(json!({"revision": 1, "date": date}))
            .await
            .assert_redirect_to(&list);
    }
    let post = Post::query()
        .filter(Post::body.eq("Inside"))
        .first()
        .await?
        .expect("post");
    app.get(format!("/workspaces/{}/calendar?week=2024-02-25", workspace.id))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("days.0.times", json!(["09:00"]))
        .equals("days.6.times", json!(["10:00"]))
        .equals("days.6.plannedDrafts", json!([{"id": post.id, "body": "Inside"}]))
        .equals("hasMorePlannedDrafts", false);
    Ok(())
}

#[laravel::test(app = auth_off)]
async fn weekly_calendar_caps_planned_drafts(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let workspace_id = &workspace.id;
    db::query!("INSERT INTO posts (id, workspace_id, body, planned_date, status, revision, created_at, updated_at)
        SELECT 'draft-' || lpad(n::text, 3, '0'), {workspace_id}, 'Draft', '2024-02-25', 'draft', 1, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP FROM generate_series(1, 201) AS n")
        .insert().await?;
    app.get(format!("/workspaces/{}/calendar?week=2024-02-25", workspace.id))
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("days.0.plannedDrafts", 200)
        .equals("hasMorePlannedDrafts", true);
    Ok(())
}
