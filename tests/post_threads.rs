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

#[laravel::test(app = auth_off)]
async fn thread_replacement_duplicate_and_delete(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let list = format!("/workspaces/{}/posts", workspace.id);
    app.post(&list).form([("body", "First")]).await;
    let post = Post::query().first().await?.expect("post");
    let url = format!("{list}/{}/thread", post.id);
    app.get(&url)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia()
        .component("posts/thread")
        .equals("workspaceId", &workspace.id)
        .equals("postId", &post.id)
        .equals("firstEntry", "First")
        .equals("revision", 1)
        .equals("replies", json!([]));
    app.put(&url)
        .json(json!({"revision": 1, "replies": ["Second", "Third"]}))
        .await
        .assert_redirect();
    app.get(&url)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("firstEntry", "First")
        .equals("revision", 2)
        .equals("replies", json!(["Second", "Third"]));
    app.put(&url)
        .json(json!({"revision": 1, "replies": ["Stale"]}))
        .await
        .assert_status(422);
    app.put(&url)
        .json(json!({"revision": 2, "replies": [1]}))
        .await
        .assert_status(422);
    app.put(&url).json(json!({"revision": 2})).await.assert_status(422);
    for replies in [
        vec!["Reply".to_owned(); 25],
        vec!["é".repeat(5_001)],
        vec!["   ".to_owned()],
    ] {
        app.put(&url)
            .json(json!({"revision": 2, "replies": replies}))
            .await
            .assert_status(422);
    }
    app.get(&url)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("replies", json!(["Second", "Third"]));
    app.post(format!("{list}/{}/duplicate", post.id))
        .form([("revision", "2")])
        .await
        .assert_redirect_to(&list);
    let posts = Post::query().get().await?;
    let duplicate = posts.iter().find(|item| item.id != post.id).expect("duplicate");
    let duplicate_url = format!("{list}/{}/thread", duplicate.id);
    app.get(&duplicate_url)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("revision", 1)
        .equals("replies", json!(["Second", "Third"]));
    app.put(&url)
        .json(json!({"revision": 2, "replies": []}))
        .await
        .assert_redirect();
    app.get(&url)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("revision", 3)
        .equals("replies", json!([]));
    app.get(&duplicate_url)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("replies", json!(["Second", "Third"]));
    app.post(format!("{list}/{}/trash", duplicate.id))
        .form([("revision", "1")])
        .await;
    app.get(&duplicate_url).await.assert_not_found();
    app.put(&duplicate_url)
        .json(json!({"revision": 2, "replies": ["No"]}))
        .await
        .assert_status(422);
    app.delete(format!("{list}/{}", duplicate.id))
        .form([("revision", "2")])
        .await;
    app.assert_database_count("post_replies", 0).await;
    app.assert_database_has("posts", json!({"id": post.id, "body": "First", "revision": 3}))
        .await;
    Ok(())
}

#[laravel::test(app = auth_on)]
async fn thread_requires_owned_workspace_and_matching_post(app: Application) -> laravel::Result<()> {
    let first = json!({"yopem_subject": "subject-one"});
    let second = json!({"yopem_subject": "subject-two"});
    app.get("/workspaces/missing/posts/missing/thread")
        .await
        .assert_redirect_to("/auth/login");
    app.post("/workspaces")
        .with_session(first.clone())
        .form([("name", "Private"), ("timezone", "UTC")])
        .await;
    app.post("/workspaces")
        .with_session(second.clone())
        .form([("name", "Other"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query()
        .filter(Workspace::name.eq("Private"))
        .first()
        .await?
        .expect("workspace");
    let other = Workspace::query()
        .filter(Workspace::name.eq("Other"))
        .first()
        .await?
        .expect("workspace");
    let list = format!("/workspaces/{}/posts", workspace.id);
    app.post(&list).with_session(first).form([("body", "Private")]).await;
    let post = Post::query().first().await?.expect("post");
    let url = format!("{list}/{}/thread", post.id);
    app.get(&url).with_session(second.clone()).await.assert_not_found();
    app.put(&url)
        .with_session(second.clone())
        .json(json!({"revision": 1, "replies": ["No"]}))
        .await
        .assert_not_found();
    let foreign = format!("/workspaces/{}/posts/{}/thread", other.id, post.id);
    app.get(&foreign).with_session(second.clone()).await.assert_not_found();
    app.put(&foreign)
        .with_session(second)
        .json(json!({"revision": 1, "replies": ["No"]}))
        .await
        .assert_not_found();
    Ok(())
}
