use app::models::{post::Post, post_share::PostShare, workspace::Workspace};
use laravel::testing::prelude::*;

fn auth_off() -> Application {
    app::testing::configure()
        .with_envs([("AUTH_MODE", "off"), ("APP_URL", "http://localhost:8011")])
        .create()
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
async fn shares_show_current_draft_and_revoke_independently(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let posts = format!("/workspaces/{}/posts", workspace.id);
    app.post(&posts).form([("body", "Original")]).await;
    let post = Post::query().first().await?.expect("post");
    let post_url = format!("{posts}/{}", post.id);
    let shares = format!("{post_url}/shares");
    app.post(&shares).await.assert_redirect_to(&shares);
    app.post(&shares).await.assert_redirect_to(&shares);
    let records = PostShare::query().order_by(PostShare::id.asc()).get().await?;
    assert_eq!(records.len(), 2);
    assert_ne!(records[0].id, records[1].id);
    let preview = format!("/preview/{}", records[0].id);
    app.get(&shares)
        .await
        .assert_ok()
        .assert_inertia()
        .component("posts/shares")
        .equals("workspaceId", &workspace.id)
        .equals("postId", &post.id)
        .equals("shares.0.id", &records[0].id)
        .equals("shares.0.url", format!("http://localhost:8011{preview}"));
    app.patch(&post_url)
        .form([("body", "Updated"), ("revision", "1")])
        .await;
    app.put(format!("{post_url}/thread"))
        .json(json!({"revision": 2, "replies": ["Private follow-up"]}))
        .await
        .assert_redirect();
    app.get(&preview)
        .await
        .assert_ok()
        .assert_header("x-robots-tag", "noindex, nofollow")
        .assert_header("cache-control", "no-store")
        .assert_header("referrer-policy", "no-referrer")
        .assert_inertia()
        .component("preview")
        .equals("body", "Updated")
        .missing("replies")
        .missing("entries");
    app.delete(format!("{shares}/{}", records[0].id))
        .await
        .assert_redirect_to(&shares);
    app.get(&preview).await.assert_not_found();
    app.get(format!("/preview/{}", records[1].id)).await.assert_ok();
    app.post(format!("{post_url}/trash")).form([("revision", "3")]).await;
    app.get(format!("/preview/{}", records[1].id)).await.assert_not_found();
    app.post(&shares).await.assert_not_found();
    app.delete(&post_url).form([("revision", "4")]).await;
    app.assert_database_missing("post_shares", json!({"id": records[1].id}))
        .await;
    app.get(format!("/preview/{}", records[1].id)).await.assert_not_found();
    Ok(())
}

#[laravel::test(app = auth_on)]
async fn shares_are_scoped_to_owned_workspace_and_post(app: Application) -> laravel::Result<()> {
    let first = json!({"yopem_subject": "subject-one"});
    let second = json!({"yopem_subject": "subject-two"});
    app.post("/workspaces")
        .with_session(first.clone())
        .form([("name", "First"), ("timezone", "UTC")])
        .await;
    app.post("/workspaces")
        .with_session(second.clone())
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
        .with_session(first.clone())
        .form([("body", "Private")])
        .await;
    let post = Post::query().first().await?.expect("post");
    let shares = format!("{posts}/{}/shares", post.id);
    app.post(&shares)
        .with_session(first.clone())
        .await
        .assert_redirect_to(&shares);
    let share = PostShare::query().first().await?.expect("share");
    app.get(&shares).await.assert_redirect_to("/auth/login");
    app.get(&shares).with_session(second.clone()).await.assert_not_found();
    app.post(&shares).with_session(second.clone()).await.assert_not_found();
    app.delete(format!("{shares}/{}", share.id))
        .with_session(second.clone())
        .await
        .assert_not_found();
    let foreign = format!("/workspaces/{}/posts/{}/shares", other.id, post.id);
    app.get(&foreign).with_session(second.clone()).await.assert_not_found();
    app.post(&foreign).with_session(second.clone()).await.assert_not_found();
    app.delete(format!("{foreign}/{}", share.id))
        .with_session(second)
        .await
        .assert_not_found();
    app.get(format!("/preview/{}", share.id)).await.assert_ok();
    app.get("/preview/missing").await.assert_not_found();
    app.post(&posts)
        .with_session(first.clone())
        .form([("body", "Another")])
        .await;
    let another = Post::query()
        .filter(Post::body.eq("Another"))
        .first()
        .await?
        .expect("post");
    app.delete(format!("{posts}/{}/shares/{}", another.id, share.id))
        .with_session(first)
        .await
        .assert_not_found();
    let id = &workspace.id;
    laravel::db::query!("UPDATE workspaces SET status = 'in_trash' WHERE id = {id}")
        .update()
        .await?;
    app.get(format!("/preview/{}", share.id)).await.assert_not_found();
    Ok(())
}
