use app::models::{posting_slot::PostingSlot, workspace::Workspace};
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
async fn slots_require_an_owner_and_hide_other_owners_data(app: Application) -> laravel::Result<()> {
    let first = json!({"yopem_subject": "subject-one"});
    let second = json!({"yopem_subject": "subject-two"});
    app.post("/workspaces")
        .with_session(first.clone())
        .form([("name", "Private"), ("timezone", "Europe/London")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let list = format!("/workspaces/{}/slots", workspace.id);
    app.get(&list).await.assert_redirect_to("/auth/login");
    app.post(&list)
        .form([("weekday", "1"), ("time", "09:00"), ("status", "active")])
        .await
        .assert_redirect_to("/auth/login");
    app.post(&list)
        .with_session(first)
        .form([("weekday", "1"), ("time", "09:00"), ("status", "active")])
        .await
        .assert_redirect_to(&list);
    let slot = PostingSlot::query().first().await?.expect("slot");
    let url = format!("/slots/{}", slot.id);
    app.get(&list).with_session(second.clone()).await.assert_not_found();
    app.post(&list)
        .with_session(second.clone())
        .form([("weekday", "2"), ("time", "10:00"), ("status", "active")])
        .await
        .assert_not_found();
    app.patch(&url)
        .with_session(second.clone())
        .form([("weekday", "2"), ("time", "10:00"), ("status", "draft")])
        .await
        .assert_not_found();
    for action in ["trash", "restore"] {
        app.post(format!("{url}/{action}"))
            .with_session(second.clone())
            .await
            .assert_not_found();
    }
    app.delete(&url).with_session(second).await.assert_not_found();
    app.patch(&url)
        .form([("weekday", "2"), ("time", "10:00"), ("status", "draft")])
        .await
        .assert_redirect_to("/auth/login");
    for action in ["trash", "restore"] {
        app.post(format!("{url}/{action}"))
            .await
            .assert_redirect_to("/auth/login");
    }
    app.delete(&url).await.assert_redirect_to("/auth/login");
    app.assert_database_has(
        "posting_slots",
        json!({"id": slot.id, "weekday": 1, "time": "09:00", "status": "active"}),
    )
    .await;
    Ok(())
}

#[laravel::test(app = auth_off)]
async fn slots_validate_lifecycle_and_duplicate_times(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "America/New_York")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let list = format!("/workspaces/{}/slots", workspace.id);
    for input in [
        json!({"weekday": -1, "time": "09:00", "status": "active"}),
        json!({"weekday": 7, "time": "09:00", "status": "active"}),
        json!({"weekday": 1, "time": "24:00", "status": "active"}),
        json!({"weekday": 1, "time": "9:00", "status": "active"}),
        json!({"weekday": 1, "time": "09:00", "status": "in_trash"}),
    ] {
        app.post(&list).json(input).await.assert_status(422);
    }
    app.post(&list)
        .form([("weekday", "1"), ("time", "09:00"), ("status", "active")])
        .await
        .assert_redirect_to(&list);
    let slot = PostingSlot::query().first().await?.expect("slot");
    let url = format!("/slots/{}", slot.id);
    app.get(&list)
        .await
        .assert_ok()
        .assert_inertia()
        .component("posting-slots")
        .equals("workspace.timezone", "America/New_York")
        .equals("slots.0.time", "09:00");
    app.post(&list)
        .from(&list)
        .form([("weekday", "1"), ("time", "09:00"), ("status", "draft")])
        .await
        .assert_redirect_back_with_errors(&["time"]);
    app.post(format!("{url}/trash")).await.assert_redirect_to(&list);
    app.post(&list)
        .form([("weekday", "1"), ("time", "09:00"), ("status", "draft")])
        .await
        .assert_redirect_to(&list);
    app.post(format!("{url}/restore"))
        .from(&list)
        .await
        .assert_redirect_back_with_errors(&["time"]);
    app.patch(&url)
        .from(&list)
        .form([("weekday", "2"), ("time", "10:00"), ("status", "active")])
        .await
        .assert_redirect_back_with_errors(&["status"]);
    app.delete(&url).await.assert_redirect_to(&list);
    app.assert_database_missing("posting_slots", json!({"id": slot.id}))
        .await;
    Ok(())
}
