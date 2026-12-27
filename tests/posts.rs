use app::models::{post::Post, workspace::Workspace};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;

fn auth_off() -> Application {
    app::testing::configure().with_env("AUTH_MODE", "off").create()
}

fn auth_on() -> Application {
    app::testing::configure()
        .with_envs([
            ("AUTH_MODE", "true"),
            ("APP_URL", "http://localhost:8011"),
            ("OIDC_CLIENTS_CLIENT_ID", "social-test"),
            ("OIDC_CLIENTS_CLIENT_SECRET", "test-secret"),
            ("OIDC_REDIRECT_URI", "http://localhost:8011/auth/callback"),
        ])
        .create()
}

#[laravel::test(app = auth_off)]
async fn draft_lifecycle_keeps_trash_in_list(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let list = format!("/workspaces/{}/posts", workspace.id);
    let response = app.post(&list).form([("body", "First draft")]).await;
    let post = Post::query().first().await?.expect("post");
    let created = format!("{list}?created={}", post.id);
    response.assert_redirect_to(&created);
    app.get(&created)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("createdPostId", &post.id);
    app.get(format!("{list}?created=missing"))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("createdPostId", json!(null));
    let url = format!("{list}/{}", post.id);
    app.get(&list)
        .await
        .assert_ok()
        .assert_inertia()
        .component("posts/index")
        .equals("createdPostId", json!(null))
        .equals("workspace.id", &workspace.id)
        .equals("workspace.name", "Studio")
        .equals("workspace.timezone", "UTC")
        .equals("workspace.status", "active")
        .equals("posts.0.id", &post.id)
        .equals("posts.0.body", "First draft")
        .equals("posts.0.status", "draft")
        .equals("posts.0.revision", 1);
    app.patch(&url)
        .form([("body", "Edited"), ("revision", "1")])
        .await
        .assert_redirect_to(&list);
    app.post(format!("{url}/trash"))
        .form([("revision", "2")])
        .await
        .assert_redirect_to(&list);
    app.get(&list)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("posts.0.status", "in_trash")
        .equals("posts.0.revision", 3);
    app.post(format!("{url}/restore"))
        .form([("revision", "3")])
        .await
        .assert_redirect_to(&list);
    app.post(format!("{url}/duplicate"))
        .form([("revision", "4")])
        .await
        .assert_redirect_to(&list);
    app.assert_database_count("posts", 2).await;
    app.delete(&url)
        .from(&list)
        .form([("revision", "4")])
        .await
        .assert_redirect_back_with_errors(&["revision"]);
    app.post(format!("{url}/trash"))
        .form([("revision", "4")])
        .await
        .assert_redirect_to(&list);
    app.delete(&url)
        .form([("revision", "5")])
        .await
        .assert_redirect_to(&list);
    app.assert_database_missing("posts", json!({"id": post.id})).await;
    Ok(())
}

#[laravel::test(app = auth_off)]
async fn stale_and_invalid_requests_do_not_lose_drafts(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let list = format!("/workspaces/{}/posts", workspace.id);
    app.post(&list).form([("body", "Original")]).await;
    let post = Post::query().first().await?.expect("post");
    let url = format!("{list}/{}", post.id);
    app.patch(&url).form([("body", "Saved"), ("revision", "1")]).await;
    app.patch(&url)
        .from(&list)
        .form([("body", "Unsaved text"), ("revision", "1")])
        .await
        .assert_redirect_back_with_errors(&["revision"])
        .assert_session_has_input("body", "Unsaved text");
    for action in ["duplicate", "trash", "restore"] {
        app.post(format!("{url}/{action}"))
            .from(&list)
            .form([("revision", "1")])
            .await
            .assert_redirect_back_with_errors(&["revision"]);
    }
    app.delete(&url)
        .from(&list)
        .form([("revision", "1")])
        .await
        .assert_redirect_back_with_errors(&["revision"]);
    app.post(&list).json(json!({"body": ""})).await.assert_status(422);
    app.patch(&url)
        .json(json!({"body": "Missing revision"}))
        .await
        .assert_status(422);
    app.assert_database_count("posts", 1).await;
    app.assert_database_has(
        "posts",
        json!({"id": post.id, "body": "Saved", "revision": 2, "status": "draft"}),
    )
    .await;
    Ok(())
}

#[laravel::test(app = auth_on)]
async fn drafts_require_owned_workspace_and_matching_post(app: Application) -> laravel::Result<()> {
    let first = json!({"yopem_subject": "subject-one"});
    let second = json!({"yopem_subject": "subject-two"});
    app.get("/workspaces/missing/posts")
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
        .expect("other");
    let list = format!("/workspaces/{}/posts", workspace.id);
    app.post(&list)
        .with_session(first.clone())
        .form([("body", "Private draft")])
        .await;
    let post = Post::query().first().await?.expect("post");
    app.get(&list).with_session(second.clone()).await.assert_not_found();
    app.post(&list)
        .with_session(second.clone())
        .form([("body", "Intrusion")])
        .await
        .assert_not_found();
    let foreign = format!("/workspaces/{}/posts/{}", other.id, post.id);
    app.patch(&foreign)
        .with_session(second.clone())
        .form([("body", "Intrusion"), ("revision", "1")])
        .await
        .assert_not_found();
    for action in ["duplicate", "trash", "restore"] {
        app.post(format!("{foreign}/{action}"))
            .with_session(second.clone())
            .form([("revision", "1")])
            .await
            .assert_not_found();
    }
    app.delete(&foreign)
        .with_session(second)
        .form([("revision", "1")])
        .await
        .assert_not_found();
    app.assert_database_has("posts", json!({"id": post.id, "body": "Private draft", "revision": 1}))
        .await;
    Ok(())
}

#[laravel::test(app = auth_off)]
async fn duplicate_copies_draft_images_with_independent_ids(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let posts = format!("/workspaces/{}/posts", workspace.id);
    app.post(&posts).form([("body", "Draft")]).await;
    let original = Post::query().first().await?.expect("original draft");
    let images = format!("{posts}/{}/images", original.id);
    let png: &[u8] = include_bytes!("fixtures/draft-image.png");
    app.post(&images)
        .attach("image", Attachment::from_data(png, "image.png"))
        .form([("revision", "1"), ("altText", "Example image")])
        .await
        .assert_redirect_to(&images);
    let original_image = db::query!("SELECT id FROM post_images WHERE post_id = {original.id}")
        .scalar::<String>()
        .await?
        .expect("original image");
    app.post(format!("{posts}/{}/duplicate", original.id))
        .form([("revision", "2")])
        .await
        .assert_redirect_to(&posts);
    let copied = Post::query()
        .get()
        .await?
        .into_iter()
        .find(|post| post.id != original.id)
        .expect("draft copy");
    let copied_image = db::query!("SELECT id FROM post_images WHERE post_id = {copied.id}")
        .scalar::<String>()
        .await?
        .expect("image copy");
    assert_ne!(copied_image, original_image);
    let copied_images = format!("{posts}/{}/images", copied.id);
    let copied_url = format!("{copied_images}/{copied_image}");
    app.get(&copied_images).await.assert_ok().assert_inertia().equals(
        "images",
        json!([{"id": copied_image, "altText": "Example image", "url": copied_url}]),
    );
    let image = app.get(&copied_url).await;
    image.assert_ok();
    assert_eq!(image.bytes().as_ref(), png);
    app.delete(&copied_url)
        .json(json!({"revision": 1}))
        .await
        .assert_redirect_to(&copied_images);
    app.get(&copied_url).await.assert_not_found();
    app.get(format!("{images}/{original_image}")).await.assert_ok();
    Ok(())
}
