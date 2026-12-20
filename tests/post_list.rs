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
async fn post_list_filters_workspace_and_created_identity(app: Application) -> laravel::Result<()> {
    for name in ["Studio", "Other"] {
        app.post("/workspaces")
            .form([("name", name), ("timezone", "UTC")])
            .await;
    }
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
    let list = format!("/workspaces/{}/posts", workspace.id);
    for body in ["Draft", "Trash"] {
        app.post(&list).form([("body", body)]).await;
    }
    app.post(format!("/workspaces/{}/posts", other.id))
        .form([("body", "Foreign")])
        .await;
    let draft = Post::query()
        .filter(Post::body.eq("Draft"))
        .first()
        .await?
        .expect("draft");
    let trash = Post::query()
        .filter(Post::body.eq("Trash"))
        .first()
        .await?
        .expect("trash");
    let foreign = Post::query()
        .filter(Post::body.eq("Foreign"))
        .first()
        .await?
        .expect("foreign");
    app.post(format!("{list}/{}/trash", trash.id))
        .form([("revision", "1")])
        .await
        .assert_redirect_to(&list);

    for query in ["", "?status=all"] {
        app.get(format!("{list}{query}"))
            .await
            .assert_ok()
            .assert_inertia()
            .component("posts/index")
            .equals("statusFilter", "all")
            .equals("planDate", json!(null))
            .has_count("posts", 2);
    }
    app.get(format!("{list}?status=draft&created={}", draft.id))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("statusFilter", "draft")
        .has_count("posts", 1)
        .equals("posts.0.id", &draft.id)
        .equals("createdPostId", &draft.id);
    app.get(format!("{list}?status=in_trash&created={}", draft.id))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("statusFilter", "in_trash")
        .has_count("posts", 1)
        .equals("posts.0.id", &trash.id)
        .equals("createdPostId", json!(null));
    for id in [&trash.id, &foreign.id] {
        app.get(format!("{list}?status=all&created={id}"))
            .await
            .assert_ok()
            .assert_inertia()
            .equals("createdPostId", json!(null));
    }
    Ok(())
}

#[laravel::test(app = auth_off)]
async fn post_list_validates_filters_and_plan_date(app: Application) -> laravel::Result<()> {
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let list = format!("/workspaces/{}/posts", workspace.id);
    app.get(format!("{list}?status=draft&planDate=2024-02-29"))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("statusFilter", "draft")
        .equals("planDate", "2024-02-29")
        .has_count("posts", 0);
    for query in [
        "planDate=",
        "planDate=2023-02-29",
        "planDate=2024-2-01",
        "planDate=0000-01-01",
        "planDate=2024-02-29T00%3A00%3A00",
        "planDate=%202024-02-29",
        "planDate=2024-02-29%20",
        "planDate=2024-02-29&planDate=2024-02-29",
        "planDate=2024-02-29&planDate=2024-03-01",
    ] {
        app.get(format!("{list}?{query}"))
            .header("Accept", "application/json")
            .await
            .assert_status(422);
    }
    for query in [
        "status=",
        "status=published",
        "status=%20draft",
        "status=draft&status=all",
    ] {
        app.get(format!("{list}?{query}"))
            .header("Accept", "application/json")
            .await
            .assert_status(422);
    }
    Ok(())
}

#[laravel::test(app = auth_off)]
async fn creation_with_plan_date_is_atomic_and_visible_on_calendar(app: Application) -> laravel::Result<()> {
    let queue = laravel::queue::fake();
    app.post("/workspaces")
        .form([("name", "Studio"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let list = format!("/workspaces/{}/posts", workspace.id);
    for date in [
        "",
        " 2024-02-29",
        "2024-02-29 ",
        "2023-02-29",
        "2024-2-29",
        "0000-01-01",
        "2024-02-29T00:00:00",
    ] {
        app.post(&list)
            .json(json!({"body": "Invalid date", "planDate": date}))
            .await
            .assert_status(422)
            .assert_invalid(&["planDate"]);
    }
    for body in ["", "   "] {
        app.post(&list)
            .json(json!({"body": body, "planDate": "2024-02-29"}))
            .await
            .assert_status(422)
            .assert_invalid(&["body"]);
    }
    app.assert_database_count("posts", 0).await;
    let response = app
        .post(&list)
        .json(json!({"body": "Planned draft", "planDate": "2024-02-29"}))
        .await;
    let post = Post::query()
        .filter(Post::body.eq("Planned draft"))
        .first()
        .await?
        .expect("post");
    response.assert_redirect_to(format!("{list}?created={}", post.id));
    app.assert_database_has(
        "posts",
        json!({
            "id": post.id, "workspace_id": workspace.id, "body": "Planned draft",
            "planned_date": "2024-02-29", "status": "draft", "revision": 1
        }),
    )
    .await;
    app.get(format!("/workspaces/{}/calendar?month=2024-02", workspace.id))
        .await
        .assert_ok()
        .assert_inertia()
        .equals(
            "days.28.plannedDrafts",
            json!([{"id": post.id, "body": "Planned draft"}]),
        );
    app.post(&list).json(json!({"body": "Unplanned"})).await;
    app.assert_database_has(
        "posts",
        json!({"body": "Unplanned", "planned_date": null, "revision": 1}),
    )
    .await;
    app.assert_database_count("posts", 2).await;
    queue.assert_nothing_pushed();
    Ok(())
}

#[laravel::test(app = auth_on)]
async fn post_list_and_planned_creation_require_workspace_access(app: Application) -> laravel::Result<()> {
    let owner = json!({"yopem_subject": "owner"});
    let other = json!({"yopem_subject": "other"});
    app.post("/workspaces")
        .with_session(owner.clone())
        .form([("name", "Private"), ("timezone", "UTC")])
        .await;
    let workspace = Workspace::query().first().await?.expect("workspace");
    let list = format!("/workspaces/{}/posts", workspace.id);
    let filtered = format!("{list}?status=draft&planDate=2024-02-29");
    app.get(&filtered).await.assert_redirect_to("/auth/login");
    app.post(&list)
        .json(json!({"body": "Guest", "planDate": "2024-02-29"}))
        .await
        .assert_redirect_to("/auth/login");
    app.get(&filtered).with_session(other.clone()).await.assert_not_found();
    app.post(&list)
        .with_session(other)
        .json(json!({"body": "Foreign", "planDate": "2024-02-29"}))
        .await
        .assert_not_found();
    app.get(&filtered).with_session(owner).await.assert_ok();
    app.assert_database_count("posts", 0).await;
    Ok(())
}
