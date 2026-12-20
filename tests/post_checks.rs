use app::models::{post::Post, workspace::Workspace};
use laravel::testing::prelude::*;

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
async fn checks_only_show_the_owners_matching_active_draft(app: Application) -> laravel::Result<()> {
    let owner = json!({"yopem_subject": "subject-one"});
    let other_owner = json!({"yopem_subject": "subject-two"});
    app.post("/workspaces")
        .with_session(owner.clone())
        .form([("name", "First"), ("timezone", "UTC")])
        .await;
    app.post("/workspaces")
        .with_session(other_owner.clone())
        .form([("name", "Second"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query()
        .filter(Workspace::name.eq("First"))
        .first()
        .await?
        .expect("workspace");
    let other = Workspace::query()
        .filter(Workspace::name.eq("Second"))
        .first()
        .await?
        .expect("workspace");
    let posts = format!("/workspaces/{}/posts", workspace.id);
    app.post(&posts)
        .with_session(owner.clone())
        .form([("body", "Private 👩‍💻 draft")])
        .await;
    let post = Post::query().first().await?.expect("post");
    let check = format!("{posts}/{}/check", post.id);
    app.get(&check).await.assert_redirect_to("/auth/login");
    app.get(&check)
        .with_session(other_owner.clone())
        .await
        .assert_not_found();
    app.get(format!("/workspaces/{}/posts/{}/check", other.id, post.id))
        .with_session(other_owner)
        .await
        .assert_not_found();
    app.get(format!("{posts}/missing/check"))
        .with_session(owner.clone())
        .await
        .assert_not_found();
    app.get(&check)
        .with_session(owner.clone())
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia()
        .component("posts/check")
        .equals("workspaceId", &workspace.id)
        .equals("body", "Private 👩‍💻 draft");
    app.post(format!("{posts}/{}/trash", post.id))
        .with_session(owner.clone())
        .form([("revision", "1")])
        .await;
    app.get(&check).with_session(owner.clone()).await.assert_not_found();
    app.post(format!("{posts}/{}/restore", post.id))
        .with_session(owner.clone())
        .form([("revision", "2")])
        .await;
    app.post(format!("/workspaces/{}/trash", workspace.id))
        .with_session(owner.clone())
        .await;
    app.get(&check).with_session(owner).await.assert_not_found();
    Ok(())
}
