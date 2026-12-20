use app::models::workspace::Workspace;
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
async fn calendar_requires_workspace_access(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .with_session(json!({"yopem_subject": "owner"}))
        .form([("name", "Private"), ("timezone", "Europe/London")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let url = format!("/workspaces/{}/calendar?month=2024-02", workspace.id);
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
async fn calendar_validates_month_and_aligns_active_weekly_slots(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "America/New_York")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let base = format!("/workspaces/{}/calendar", workspace.id);
    app.travel_to(
        "2024-03-01T00:30:00Z"
            .parse::<laravel::time::Timestamp>()
            .expect("timestamp"),
    );
    app.get(&base)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("month", "2024-02")
        .equals("days.0.times", json!([]));
    for month in [
        "",
        "2024-2",
        "2024-00",
        "2024-13",
        "0000-01",
        "abc",
        "2024-02-01",
        "%202024-02",
        "2024-02&month=2024-03",
    ] {
        app.get(format!("{base}?month={month}"))
            .header("Accept", "application/json")
            .await
            .assert_status(422);
    }
    app.post("/workspaces")
        .form([("name", "Other"), ("timezone", "UTC")])
        .await;
    let other = Workspace::query()
        .filter(Workspace::name.eq("Other".to_owned()))
        .first()
        .await?
        .expect("other workspace");
    let other_slots = format!("/workspaces/{}/slots", other.id);
    app.post(&other_slots)
        .form([("weekday", "4"), ("time", "08:00"), ("status", "active")])
        .await
        .assert_redirect_to(&other_slots);
    let slots = format!("/workspaces/{}/slots", workspace.id);
    for (weekday, time, status) in [
        ("0", "09:00", "active"),
        ("4", "10:00", "active"),
        ("4", "11:00", "draft"),
        ("4", "12:00", "active"),
    ] {
        app.post(&slots)
            .form([("weekday", weekday), ("time", time), ("status", status)])
            .await
            .assert_redirect_to(&slots);
    }
    let trashed = app::models::posting_slot::PostingSlot::query()
        .filter(app::models::posting_slot::PostingSlot::time.eq("12:00".to_owned()))
        .first()
        .await?
        .expect("slot");
    app.post(format!("/slots/{}/trash", trashed.id))
        .await
        .assert_redirect_to(&slots);
    app.get(format!("{base}?month=2024-02"))
        .await
        .assert_ok()
        .assert_inertia()
        .component("calendar")
        .equals("workspace.timezone", "America/New_York")
        .equals("month", "2024-02")
        .equals("firstWeekday", 4)
        .equals("days.0.times", json!(["10:00"]))
        .equals("days.3.times", json!(["09:00"]))
        .equals("days.7.times", json!(["10:00"]))
        .equals("days.28.date", "2024-02-29")
        .equals("days.28.times", json!(["10:00"]))
        .equals("previousMonth", "2024-01")
        .equals("nextMonth", "2024-03");
    app.get(format!("{base}?month=2024-09"))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("firstWeekday", 0)
        .equals("days.0.times", json!(["09:00"]))
        .equals("days.29.date", "2024-09-30");
    Ok(())
}
