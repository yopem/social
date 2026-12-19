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

#[laravel::test(app = auth_off)]
async fn local_workspace_can_be_created_listed_and_updated(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "Europe/Paris")])
        .await
        .assert_redirect_to("/workspaces");
    let workspace = Workspace::query().first().await?.expect("created workspace");
    app.get("/workspaces")
        .await
        .assert_ok()
        .assert_inertia()
        .component("workspaces")
        .equals("workspaces.0.id", &workspace.id)
        .equals("workspaces.0.name", "Studio")
        .equals("workspaces.0.timezone", "Europe/Paris")
        .equals("workspaces.0.status", "active");
    app.patch(format!("/workspaces/{}", workspace.id))
        .form([("name", "Renamed"), ("timezone", "UTC")])
        .await
        .assert_redirect_to("/workspaces");
    app.assert_database_has(
        "workspaces",
        json!({ "id": workspace.id, "name": "Renamed", "timezone": "UTC" }),
    )
    .await;
    Ok(())
}

#[laravel::test(app = auth_off)]
async fn invalid_workspace_input_does_not_write(app: Application) {
    for (name, timezone) in [("", "UTC"), ("Valid", "not/a-timezone"), ("Valid", "")] {
        app.post("/workspaces")
            .json(json!({ "name": name, "timezone": timezone }))
            .await
            .assert_status(422);
    }
    app.assert_database_count("workspaces", 0).await;
}

#[laravel::test(app = auth_on)]
async fn guests_cannot_access_workspaces(app: Application) {
    app.get("/workspaces").await.assert_redirect_to("/auth/login");
    app.get("/workspaces/missing/posts")
        .await
        .assert_redirect_to("/auth/login");
    app.delete("/workspaces/missing/posts/missing")
        .await
        .assert_redirect_to("/auth/login");
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await
        .assert_redirect_to("/auth/login");
    app.patch("/workspaces/missing")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await
        .assert_redirect_to("/auth/login");
}

#[laravel::test(app = auth_on)]
async fn workspaces_are_isolated_by_verified_subject(app: Application) -> laravel::Result<()> {
    let first = json!({ "yopem_subject": "subject-one" });
    let second = json!({ "yopem_subject": "subject-two" });
    app.post("/workspaces")
        .with_session(first.clone())
        .form([("name", "Private"), ("timezone", "UTC")])
        .await
        .assert_redirect_to("/workspaces");
    let workspace = Workspace::query().first().await?.expect("created workspace");
    app.get("/workspaces")
        .with_session(second.clone())
        .await
        .assert_ok()
        .assert_inertia()
        .equals("workspaces", json!([]));
    app.patch(format!("/workspaces/{}", workspace.id))
        .with_session(second)
        .form([("name", "Stolen"), ("timezone", "UTC")])
        .await
        .assert_not_found();
    app.get("/workspaces")
        .with_session(first)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("workspaces.0.name", "Private");
    app.assert_database_has("workspaces", json!({ "id": workspace.id, "name": "Private" }))
        .await;
    Ok(())
}
