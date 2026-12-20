use app::models::{post::Post, post_share::PostShare, workspace::Workspace};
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
    app.post("/workspaces/missing/trash")
        .await
        .assert_redirect_to("/auth/login");
    app.post("/workspaces/missing/restore")
        .await
        .assert_redirect_to("/auth/login");
    app.delete("/workspaces/missing")
        .form([("name", "Studio")])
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

#[laravel::test(app = auth_off)]
async fn workspace_trash_restore_and_delete_cascade(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let url = format!("/workspaces/{}", workspace.id);
    let posts = format!("{url}/posts");
    app.post(&posts).form([("body", "Private draft")]).await;
    let post = Post::query().first().await?.expect("post");
    let shares = format!("{posts}/{}/shares", post.id);
    app.post(&shares).await.assert_redirect_to(&shares);
    let share = PostShare::query().first().await?.expect("share");
    let preview = format!("/preview/{}", share.id);
    app.get(&preview).await.assert_ok();

    app.delete(&url)
        .json(json!({"name": "Studio"}))
        .await
        .assert_not_found();
    app.post(format!("{url}/restore")).await.assert_not_found();
    app.post(format!("{url}/trash")).await.assert_redirect_to("/workspaces");
    app.post(format!("{url}/trash")).await.assert_not_found();
    app.get("/workspaces")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("workspaces.0.id", &workspace.id)
        .equals("workspaces.0.status", "in_trash");
    app.get(&posts).await.assert_not_found();
    app.get(&preview).await.assert_not_found();
    app.delete(&url)
        .json(json!({}))
        .await
        .assert_status(422)
        .assert_invalid(&["name"]);
    app.delete(&url)
        .json(json!({"name": "studio"}))
        .await
        .assert_status(422)
        .assert_invalid(&["name"]);
    app.delete(&url)
        .json(json!({"name": " Studio "}))
        .await
        .assert_status(422)
        .assert_invalid(&["name"]);
    app.delete(&url)
        .form([("name", " Studio ")])
        .await
        .assert_invalid(&["name"]);
    app.assert_database_has("workspaces", json!({"id": workspace.id, "status": "in_trash"}))
        .await;
    app.post(format!("{url}/restore"))
        .await
        .assert_redirect_to("/workspaces");
    app.get(&preview).await.assert_ok();
    app.post(format!("{url}/restore")).await.assert_not_found();
    app.post(format!("{url}/trash")).await.assert_redirect_to("/workspaces");
    app.delete(&url)
        .json(json!({"name": "Studio"}))
        .await
        .assert_status(422)
        .assert_json_path(
            "errors.name",
            json!(["Create or restore another workspace before deleting this one."]),
        );
    app.post("/workspaces")
        .form([("name", "Another"), ("timezone", "UTC")])
        .await
        .assert_redirect_to("/workspaces");
    let another = Workspace::query()
        .filter(Workspace::name.eq("Another"))
        .first()
        .await?
        .expect("another workspace");
    let another_url = format!("/workspaces/{}", another.id);
    app.post(format!("{another_url}/trash"))
        .await
        .assert_redirect_to("/workspaces");
    app.delete(&url)
        .json(json!({"name": "Studio"}))
        .await
        .assert_status(422)
        .assert_json_path(
            "errors.name",
            json!(["Create or restore another workspace before deleting this one."]),
        );
    app.post(format!("{another_url}/restore"))
        .await
        .assert_redirect_to("/workspaces");
    app.delete(&url)
        .json(json!({"name": "studio"}))
        .await
        .assert_status(422)
        .assert_json_path("errors.name", json!(["Enter the workspace name exactly."]));
    app.delete(&url)
        .form([("name", "Studio")])
        .await
        .assert_redirect_to("/workspaces");
    app.assert_database_missing("workspaces", json!({"id": workspace.id}))
        .await;
    app.assert_database_missing("posts", json!({"id": post.id})).await;
    app.assert_database_missing("post_shares", json!({"id": share.id}))
        .await;
    app.get(&preview).await.assert_not_found();
    app.post(format!("{url}/restore")).await.assert_not_found();
    app.delete(&url)
        .json(json!({"name": "Studio"}))
        .await
        .assert_not_found();
    app.delete(&url).json(json!({})).await.assert_not_found();
    Ok(())
}

#[laravel::test(app = auth_on)]
async fn workspace_lifecycle_is_owner_only(app: Application) -> laravel::Result<()> {
    let owner = json!({"yopem_subject": "owner"});
    let other = json!({"yopem_subject": "other"});
    app.post("/workspaces")
        .with_session(owner.clone())
        .form([("name", "Private"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let url = format!("/workspaces/{}", workspace.id);
    app.post(format!("{url}/trash"))
        .with_session(other.clone())
        .await
        .assert_not_found();
    app.post(format!("{url}/restore"))
        .with_session(other.clone())
        .await
        .assert_not_found();
    app.delete(&url)
        .with_session(other.clone())
        .json(json!({"name": "Private"}))
        .await
        .assert_not_found();
    app.post(format!("{url}/trash"))
        .with_session(owner.clone())
        .await
        .assert_redirect_to("/workspaces");
    app.post(format!("{url}/restore"))
        .with_session(other.clone())
        .await
        .assert_not_found();
    app.delete(&url)
        .with_session(other.clone())
        .json(json!({"name": "wrong"}))
        .await
        .assert_not_found();
    app.post("/workspaces")
        .with_session(other)
        .form([("name", "Other workspace"), ("timezone", "UTC")])
        .await
        .assert_redirect_to("/workspaces");
    app.delete(&url)
        .with_session(owner.clone())
        .json(json!({"name": "Private"}))
        .await
        .assert_status(422)
        .assert_json_path(
            "errors.name",
            json!(["Create or restore another workspace before deleting this one."]),
        );
    app.delete(&url)
        .with_session(owner.clone())
        .json(json!({"name": "wrong"}))
        .await
        .assert_status(422)
        .assert_json_path("errors.name", json!(["Enter the workspace name exactly."]));
    app.assert_database_has("workspaces", json!({"id": workspace.id, "status": "in_trash"}))
        .await;
    app.post(format!("{url}/restore"))
        .with_session(owner)
        .await
        .assert_redirect_to("/workspaces");
    Ok(())
}
