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

#[derive(db::FromRow)]
struct ImageId {
    id: String,
}

const PNG: &[u8] = include_bytes!("fixtures/draft-image.png");
const JPEG: &[u8] = include_bytes!("fixtures/draft-image.jpg");
const WEBP: &[u8] = include_bytes!("fixtures/draft-image.webp");
const WIDE_PNG: &[u8] = include_bytes!("fixtures/oversize-draft-image.png");

#[laravel::test(app = auth_off)]
async fn image_lifecycle_and_revision_guard(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let posts = format!("/workspaces/{}/posts", workspace.id);
    app.post(&posts).form([("body", "Draft")]).await;
    let post = Post::query().first().await?.expect("post");
    let url = format!("{posts}/{}/images", post.id);
    app.get(&url)
        .await
        .assert_ok()
        .assert_inertia()
        .component("posts/images")
        .equals("workspaceId", &workspace.id)
        .equals("postId", &post.id)
        .equals("revision", 1)
        .equals("images", json!([]));
    app.post(&url)
        .attach("image", Attachment::from_data(PNG, "misleading.svg"))
        .form([("revision", "1"), ("altText", "First")])
        .await
        .assert_redirect_to(&url);
    let post_id = &post.id;
    let image = db::query!("SELECT id FROM post_images WHERE post_id = {post_id}")
        .select_one_as::<ImageId>()
        .await?
        .expect("image");
    let member = format!("{url}/{}", image.id);
    app.get(&url)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia()
        .equals("revision", 2)
        .equals("images", json!([{"id": image.id, "altText": "First", "url": member}]));
    let response = app.get(&member).await;
    response
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header("x-content-type-options", "nosniff")
        .assert_header("cache-control", "no-store");
    assert_eq!(response.bytes().as_ref(), PNG);
    app.patch(format!("{url}/missing"))
        .json(json!({"revision": 2, "altText": "No"}))
        .await
        .assert_not_found();
    app.patch(&member).json(json!({"revision": 2})).await.assert_status(422);
    app.patch(&member)
        .json(json!({"revision": 1, "altText": "Stale"}))
        .await
        .assert_status(422);
    app.patch(&member)
        .json(json!({"revision": 2, "altText": "Changed"}))
        .await
        .assert_redirect_to(&url);
    app.patch(&member)
        .json(json!({"revision": 2, "altText": "Unsaved edit"}))
        .await
        .assert_status(422);
    app.get(&url)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("revision", 3)
        .equals("images", json!([{"id": image.id, "altText": "Changed", "url": member}]));
    app.delete(&member)
        .json(json!({"revision": 2}))
        .await
        .assert_status(422);
    app.delete(&member)
        .json(json!({"revision": 3}))
        .await
        .assert_redirect_to(&url);
    app.get(&member).await.assert_not_found();
    app.get(&url)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("revision", 4)
        .equals("images", json!([]));
    Ok(())
}

#[laravel::test(app = auth_off)]
async fn images_reject_invalid_uploads_and_count_without_changing_revision(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let posts = format!("/workspaces/{}/posts", workspace.id);
    app.post(&posts).form([("body", "Draft")]).await;
    let post = Post::query().first().await?.expect("post");
    let url = format!("{posts}/{}/images", post.id);
    let mut oversized = PNG.to_vec();
    oversized.resize(2 * 1024 * 1024 + 1, 0);
    for data in [b"<svg/>".to_vec(), PNG[..16].to_vec(), WIDE_PNG.to_vec(), oversized] {
        app.post(&url)
            .attach("image", Attachment::from_data(data, "image.png"))
            .form([("revision", "1")])
            .await
            .assert_invalid(&["image"]);
    }
    let long_alt = "x".repeat(501);
    app.post(&url)
        .attach("image", Attachment::from_data(PNG, "image.png"))
        .form([("revision", "1"), ("altText", long_alt.as_str())])
        .await
        .assert_invalid(&["altText"]);
    let valid = [("png", PNG), ("jpeg", JPEG), ("webp", WEBP), ("png", PNG)];
    for (index, (format, data)) in valid.into_iter().enumerate() {
        app.post(&url)
            .attach("image", Attachment::from_data(data, "image.png"))
            .form([("revision", (index + 1).to_string())])
            .await
            .assert_redirect_to(&url);
        app.assert_database_has("post_images", json!({"mime_type": format!("image/{format}")}))
            .await;
    }
    app.post(&url)
        .attach("image", Attachment::from_data(PNG, "image.png"))
        .form([("revision", "1")])
        .await
        .assert_invalid(&["revision"]);
    app.post(&url)
        .attach("image", Attachment::from_data(PNG, "image.png"))
        .form([("revision", "5")])
        .await
        .assert_invalid(&["image"]);
    app.get(&url).await.assert_ok().assert_inertia().equals("revision", 5);
    app.assert_database_count("post_images", 4).await;
    Ok(())
}

#[laravel::test(app = auth_on)]
async fn images_require_owned_workspace_and_matching_post(app: Application) -> laravel::Result<()> {
    let owner = json!({"yopem_subject": "owner"});
    let foreign = json!({"yopem_subject": "foreign"});
    app.get("/workspaces/missing/posts/missing/images")
        .await
        .assert_redirect_to("/auth/login");
    app.post("/workspaces")
        .with_session(owner.clone())
        .form([("name", "Private"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let posts = format!("/workspaces/{}/posts", workspace.id);
    app.post(&posts)
        .with_session(owner.clone())
        .form([("body", "Draft")])
        .await;
    let post = Post::query().first().await?.expect("post");
    let url = format!("{posts}/{}/images", post.id);
    app.post(&url)
        .with_session(owner.clone())
        .attach("image", Attachment::from_data(PNG, "a.png"))
        .form([("revision", "1")])
        .await
        .assert_redirect();
    let post_id = &post.id;
    let image = db::query!("SELECT id FROM post_images WHERE post_id = {post_id}")
        .select_one_as::<ImageId>()
        .await?
        .expect("image");
    let member = format!("{url}/{}", image.id);
    app.get(&url).with_session(foreign.clone()).await.assert_not_found();
    app.post(&url)
        .with_session(foreign.clone())
        .attach("image", Attachment::from_data(PNG, "a.png"))
        .form([("revision", "2")])
        .await
        .assert_not_found();
    app.get(&member).with_session(foreign.clone()).await.assert_not_found();
    app.get(format!("{posts}/missing/images/{}", image.id))
        .with_session(owner.clone())
        .await
        .assert_not_found();
    app.patch(&member)
        .with_session(foreign.clone())
        .json(json!({"revision": 2, "altText": "No"}))
        .await
        .assert_not_found();
    app.delete(&member)
        .with_session(foreign)
        .json(json!({"revision": 2}))
        .await
        .assert_not_found();
    app.post(format!("{posts}/{}/trash", post.id))
        .with_session(owner.clone())
        .form([("revision", "2")])
        .await;
    app.get(&member).with_session(owner.clone()).await.assert_not_found();
    app.delete(format!("{posts}/{}", post.id))
        .with_session(owner)
        .form([("revision", "3")])
        .await;
    app.assert_database_count("post_images", 0).await;
    Ok(())
}
