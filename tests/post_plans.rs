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
async fn plans_are_revision_guarded_and_never_dispatch(app: Application) -> laravel::Result<()> {
    let queue = laravel::queue::fake();
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let list = format!("/workspaces/{}/posts", workspace.id);
    app.post(&list).form([("body", "Draft")]).await;
    let post = Post::query().first().await?.expect("post");
    let plan = format!("{list}/{}/plan", post.id);
    for date in [
        "2023-02-29",
        " 2024-02-29 ",
        "2024-2-01",
        "0000-01-01",
        "2024-01-01T00:00:00",
        "",
    ] {
        app.patch(&plan)
            .json(json!({"revision": 1, "date": date}))
            .await
            .assert_status(422);
    }
    app.patch(&plan).json(json!({"revision": 1})).await.assert_status(422);
    app.patch(&plan)
        .json(json!({"revision": 1, "date": "2024-02-29"}))
        .await
        .assert_redirect_to(&list);
    app.get(&list)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("posts.0.planned_date", "2024-02-29");
    app.patch(&plan)
        .json(json!({"revision": 1, "date": null}))
        .await
        .assert_status(422);
    app.assert_database_has("posts", json!({"id": post.id, "status": "draft", "revision": 2}))
        .await;
    app.patch(&plan)
        .json(json!({"revision": 2, "date": null}))
        .await
        .assert_redirect_to(&list);
    app.get(&list)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("posts.0.planned_date", json!(null));
    app.post(format!("{list}/{}/trash", post.id))
        .form([("revision", "3")])
        .await
        .assert_redirect_to(&list);
    app.patch(&plan)
        .json(json!({"revision": 4, "date": "2024-03-01"}))
        .await
        .assert_status(422);
    app.assert_database_has(
        "posts",
        json!({"id": post.id, "planned_date": null, "status": "in_trash", "revision": 4}),
    )
    .await;
    queue.assert_nothing_pushed();
    Ok(())
}

#[laravel::test(app = auth_on)]
async fn plan_requires_workspace_owner_and_matching_post(app: Application) -> laravel::Result<()> {
    let owner = json!({"yopem_subject": "owner"});
    let other = json!({"yopem_subject": "other"});
    app.post("/workspaces")
        .with_session(owner.clone())
        .form([("name", "Private"), ("timezone", "UTC")])
        .await;
    app.post("/workspaces")
        .with_session(other.clone())
        .form([("name", "Other"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query()
        .filter(Workspace::name.eq("Private"))
        .first()
        .await?
        .expect("workspace");
    let foreign = Workspace::query()
        .filter(Workspace::name.eq("Other"))
        .first()
        .await?
        .expect("workspace");
    let list = format!("/workspaces/{}/posts", workspace.id);
    app.post(&list).with_session(owner).form([("body", "Private")]).await;
    let post = Post::query().first().await?.expect("post");
    let plan = format!("{list}/{}/plan", post.id);
    app.patch(&plan)
        .json(json!({"revision": 1, "date": null}))
        .await
        .assert_redirect_to("/auth/login");
    app.patch(&plan)
        .with_session(other.clone())
        .json(json!({"revision": 1, "date": "2024-02-29"}))
        .await
        .assert_not_found();
    app.patch(format!("/workspaces/{}/posts/{}/plan", foreign.id, post.id))
        .with_session(other)
        .json(json!({"revision": 1, "date": "2024-02-29"}))
        .await
        .assert_not_found();
    app.assert_database_has("posts", json!({"id": post.id, "planned_date": null, "revision": 1}))
        .await;
    Ok(())
}
