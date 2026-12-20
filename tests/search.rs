use app::models::{post::Post, workspace::Workspace};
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
async fn search_only_returns_active_owned_workspaces_and_drafts(app: Application) -> laravel::Result<()> {
    let owner = json!({"yopem_subject": "owner"});
    let other = json!({"yopem_subject": "other"});
    app.get("/search?q=needle").await.assert_redirect_to("/auth/login");
    for (name, session) in [
        ("Needle one", owner.clone()),
        ("Needle two", owner.clone()),
        ("Needle trash", owner.clone()),
        ("Needle foreign", other.clone()),
    ] {
        app.post("/workspaces")
            .with_session(session)
            .form([("name", name), ("timezone", "UTC")])
            .await;
    }
    let workspaces = Workspace::query().order_by(Workspace::name.asc()).get().await?;
    for workspace in &workspaces {
        let session = if workspace.name == "Needle foreign" {
            other.clone()
        } else {
            owner.clone()
        };
        app.post(format!("/workspaces/{}/posts", workspace.id))
            .with_session(session)
            .form([("body", "Needle draft")])
            .await;
    }
    let trashed = workspaces
        .iter()
        .find(|workspace| workspace.name == "Needle trash")
        .unwrap();
    app.post(format!("/workspaces/{}/trash", trashed.id))
        .with_session(owner.clone())
        .await;
    let first = workspaces
        .iter()
        .find(|workspace| workspace.name == "Needle one")
        .unwrap();
    app.post(format!("/workspaces/{}/posts", first.id))
        .with_session(owner.clone())
        .form([("body", "Needle discarded")])
        .await;
    let discarded = Post::query()
        .filter(Post::body.eq("Needle discarded"))
        .first()
        .await?
        .unwrap();
    app.post(format!("/workspaces/{}/posts/{}/trash", first.id, discarded.id))
        .with_session(owner.clone())
        .form([("revision", "1")])
        .await;
    let second = workspaces
        .iter()
        .find(|workspace| workspace.name == "Needle two")
        .unwrap();
    let first_post = Post::query()
        .filter(Post::workspace_id.eq(first.id.clone()) & Post::body.eq("Needle draft"))
        .first()
        .await?
        .unwrap();
    let second_post = Post::query()
        .filter(Post::workspace_id.eq(second.id.clone()) & Post::body.eq("Needle draft"))
        .first()
        .await?
        .unwrap();
    app.get("/search?q=needle")
        .with_session(owner)
        .await
        .assert_ok()
        .assert_header_contains("cache-control", "no-store")
        .assert_inertia()
        .component("search")
        .equals("query", "needle")
        .has_count("workspaces", 2)
        .contains("workspaces", json!({"id": first.id, "name": first.name}))
        .contains("workspaces", json!({"id": second.id, "name": second.name}))
        .has_count("drafts", 2)
        .contains("drafts", json!({"id": first_post.id, "workspace_id": first.id, "workspace_name": first.name, "body": "Needle draft"}))
        .contains("drafts", json!({"id": second_post.id, "workspace_id": second.id, "workspace_name": second.name, "body": "Needle draft"}));
    Ok(())
}

#[laravel::test(app = auth_off)]
async fn search_matches_literals_and_bounds_results(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.unwrap();
    let path = format!("/workspaces/{}/posts", workspace.id);
    for body in ["100% true", "100 percent", "under_score", "underXscore", "back\\slash"] {
        app.post(&path).form([("body", body)]).await;
    }
    for (query, body) in [
        ("%25", "100% true"),
        ("under_score", "under_score"),
        ("back%5Cslash", "back\\slash"),
    ] {
        app.get(format!("/search?q={query}"))
            .await
            .assert_ok()
            .assert_inertia()
            .has_count("drafts", 1)
            .equals("drafts.0.body", body)
            .equals("drafts.0.workspace_id", &workspace.id);
    }
    app.get("/search?q=%20%20")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("drafts", 0)
        .has_count("workspaces", 0);
    for _ in 0..25 {
        app.post(&path).form([("body", "Bounded result")]).await;
    }
    app.get("/search?q=bounded")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("drafts", 20);
    for index in 0..25 {
        app.post("/workspaces")
            .form([("name", format!("Bounded {index}")), ("timezone", "UTC".to_owned())])
            .await;
    }
    app.get("/search?q=bounded")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("workspaces", 20);
    app.get("/search?q=%00")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("drafts", 0);
    Ok(())
}
