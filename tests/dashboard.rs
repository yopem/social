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

#[laravel::test(app = auth_off)]
async fn checklist_tracks_current_workspace_drafts_and_active_slots(app: Application) -> laravel::Result<()> {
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
        .expect("other");
    let page = format!("/workspaces/{}", workspace.id);
    app.post(format!("/workspaces/{}/posts", other.id))
        .form([("body", "other")])
        .await;
    app.post(format!("/workspaces/{}/slots", other.id))
        .form([("weekday", "1"), ("time", "09:00"), ("status", "active")])
        .await;
    app.post(format!("{page}/slots"))
        .form([("weekday", "2"), ("time", "09:00"), ("status", "draft")])
        .await;
    app.get(&page)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("onboarding.dismissed", false)
        .equals("onboarding.workspace", true)
        .equals("onboarding.draft", false)
        .equals("onboarding.slot", false);
    app.post(format!("{page}/posts")).form([("body", "first")]).await;
    app.post(format!("{page}/slots"))
        .form([("weekday", "3"), ("time", "10:00"), ("status", "active")])
        .await;
    app.get(&page)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("onboarding.draft", true)
        .equals("onboarding.slot", true);
    let post = Post::query()
        .filter(Post::workspace_id.eq(workspace.id.clone()))
        .first()
        .await?
        .expect("post");
    app.post(format!("{page}/posts/{}/trash", post.id))
        .form([("revision", "1")])
        .await;
    let slot = app::models::posting_slot::PostingSlot::query()
        .filter(
            app::models::posting_slot::PostingSlot::workspace_id.eq(workspace.id.clone())
                & app::models::posting_slot::PostingSlot::status.eq("active"),
        )
        .first()
        .await?
        .expect("slot");
    app.post(format!("/slots/{}/trash", slot.id)).await;
    app.get(&page)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("onboarding.draft", false)
        .equals("onboarding.slot", false);
    Ok(())
}

#[laravel::test(app = auth_on)]
async fn checklist_dismissal_is_persistent_scoped_and_owner_only(app: Application) -> laravel::Result<()> {
    let owner = json!({"yopem_subject": "owner"});
    let other = json!({"yopem_subject": "other"});
    for name in ["Studio", "Second"] {
        app.post("/workspaces")
            .with_session(owner.clone())
            .form([("name", name), ("timezone", "UTC")])
            .await;
    }
    let workspace = Workspace::query()
        .filter(Workspace::name.eq("Studio"))
        .first()
        .await?
        .expect("workspace");
    let second = Workspace::query()
        .filter(Workspace::name.eq("Second"))
        .first()
        .await?
        .expect("workspace");
    let page = format!("/workspaces/{}", workspace.id);
    let action = format!("{page}/onboarding");
    app.post(&action)
        .form([("state", "dismissed")])
        .await
        .assert_redirect_to("/auth/login");
    app.post(&action)
        .with_session(other)
        .form([("state", "dismissed")])
        .await
        .assert_not_found();
    app.post(&action)
        .with_session(owner.clone())
        .json(json!({"state": "invalid"}))
        .await
        .assert_status(422);
    app.post(&action)
        .with_session(owner.clone())
        .form([("state", "dismissed")])
        .await
        .assert_redirect_to(&page);
    app.get(&page)
        .with_session(owner.clone())
        .await
        .assert_ok()
        .assert_inertia()
        .equals("onboarding.dismissed", true);
    app.get(format!("/workspaces/{}", second.id))
        .with_session(owner.clone())
        .await
        .assert_ok()
        .assert_inertia()
        .equals("onboarding.dismissed", false);
    app.post(&action)
        .with_session(owner.clone())
        .form([("state", "open")])
        .await
        .assert_redirect_to(&page);
    app.get(&page)
        .with_session(owner)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("onboarding.dismissed", false);
    Ok(())
}
