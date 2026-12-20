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

#[laravel::test(app = auth_off)]
async fn empty_dashboard_shows_active_workspace_and_zero_counts(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "Europe/Paris")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    app.get(format!("/workspaces/{}", workspace.id))
        .await
        .assert_ok()
        .assert_header_contains("cache-control", "no-store")
        .assert_inertia()
        .component("dashboard")
        .equals(
            "workspace",
            json!({"id": workspace.id, "name": "Studio", "timezone": "Europe/Paris", "status": "active"}),
        )
        .equals(
            "workspaces",
            json!([{"id": workspace.id, "name": "Studio", "timezone": "Europe/Paris", "status": "active"}]),
        )
        .equals("recentPosts", json!([]))
        .equals("draftCount", 0)
        .equals("trashCount", 0);
    Ok(())
}

#[laravel::test(app = auth_off)]
async fn dashboard_counts_all_posts_and_orders_recent_drafts(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    app.post("/workspaces")
        .form([("name", "Other"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query()
        .filter(Workspace::name.eq("Studio"))
        .first()
        .await?
        .expect("workspace");
    let other = Workspace::query()
        .filter(Workspace::name.eq("Other"))
        .first()
        .await?
        .expect("other workspace");
    let posts = format!("/workspaces/{}/posts", workspace.id);
    for body in ["old", "tie-one", "tie-two", "new-one", "new-two", "newest", "trash"] {
        app.post(&posts).form([("body", body)]).await;
    }
    app.post(format!("/workspaces/{}/posts", other.id))
        .form([("body", "other draft")])
        .await;
    let trash = Post::query()
        .filter(Post::body.eq("trash"))
        .first()
        .await?
        .expect("trash post");
    app.post(format!("{posts}/{}/trash", trash.id))
        .form([("revision", "1")])
        .await;
    let workspace_id = &workspace.id;
    db::query!(
        "UPDATE posts SET updated_at = TIMESTAMP '2024-01-01' + INTERVAL '1 day' *
        CASE body WHEN 'old' THEN 0 WHEN 'tie-one' THEN 1 WHEN 'tie-two' THEN 1
        WHEN 'new-one' THEN 2 WHEN 'new-two' THEN 3 WHEN 'newest' THEN 4 ELSE 5 END
        WHERE workspace_id = {workspace_id}"
    )
    .update()
    .await?;
    let ties = Post::query()
        .filter(Post::workspace_id.eq(workspace.id.clone()) & (Post::body.eq("tie-one") | Post::body.eq("tie-two")))
        .order_by(Post::id.asc())
        .get()
        .await?;
    app.get(format!("/workspaces/{}", workspace.id))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("draftCount", 6)
        .equals("trashCount", 1)
        .has_count("recentPosts", 5)
        .equals("recentPosts.0.body", "newest")
        .equals("recentPosts.1.body", "new-two")
        .equals("recentPosts.2.body", "new-one")
        .equals("recentPosts.3.id", &ties[0].id)
        .equals("recentPosts.4.id", &ties[1].id)
        .equals("recentPosts.0.status", "draft")
        .equals("recentPosts.0.revision", 1)
        .missing("recentPosts.0.workspace_id");
    Ok(())
}

#[laravel::test(app = auth_on)]
async fn dashboard_requires_access_and_only_lists_active_owned_workspaces(app: Application) -> laravel::Result<()> {
    let first = json!({"yopem_subject": "subject-one"});
    let second = json!({"yopem_subject": "subject-two"});
    for (name, session) in [
        ("Private", first.clone()),
        ("Switch", first.clone()),
        ("Trashed", first.clone()),
        ("Foreign", second.clone()),
    ] {
        app.post("/workspaces")
            .with_session(session)
            .form([("name", name), ("timezone", "UTC")])
            .await;
    }
    let private = Workspace::query()
        .filter(Workspace::name.eq("Private"))
        .first()
        .await?
        .expect("private workspace");
    let switch = Workspace::query()
        .filter(Workspace::name.eq("Switch"))
        .first()
        .await?
        .expect("switch workspace");
    let trashed = Workspace::query()
        .filter(Workspace::name.eq("Trashed"))
        .first()
        .await?
        .expect("trashed workspace");
    let foreign = Workspace::query()
        .filter(Workspace::name.eq("Foreign"))
        .first()
        .await?
        .expect("foreign workspace");
    app.post(format!("/workspaces/{}/trash", trashed.id))
        .with_session(first.clone())
        .await;
    let url = format!("/workspaces/{}", private.id);
    app.get(&url).await.assert_redirect_to("/auth/login");
    app.get(&url).with_session(second.clone()).await.assert_not_found();
    app.get(format!("/workspaces/{}", foreign.id))
        .with_session(first.clone())
        .await
        .assert_not_found();
    app.get(format!("/workspaces/{}", trashed.id))
        .with_session(first.clone())
        .await
        .assert_not_found();
    app.get("/workspaces/missing")
        .with_session(first.clone())
        .await
        .assert_not_found();
    app.get(&url)
        .with_session(first)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("workspaces", 2)
        .contains(
            "workspaces",
            json!({"id": private.id, "name": "Private", "timezone": "UTC", "status": "active"}),
        )
        .contains(
            "workspaces",
            json!({"id": switch.id, "name": "Switch", "timezone": "UTC", "status": "active"}),
        );
    Ok(())
}
