use app::models::{post::Post, workspace::Workspace};
use laravel::testing::prelude::*;

fn auth_off() -> Application {
    app::testing::configure().with_env("AUTH_MODE", "off").create()
}

#[laravel::test(app = auth_off)]
async fn calendar_lists_only_owned_planned_drafts_in_id_order(app: Application) -> laravel::Result<()> {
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
        .expect("workspace");
    let list = format!("/workspaces/{}/posts", workspace.id);
    let other_list = format!("/workspaces/{}/posts", other.id);
    for body in ["First", "Second", "Trash", "Another month"] {
        app.post(&list).form([("body", body)]).await;
        let post = Post::query().filter(Post::body.eq(body)).first().await?.expect("post");
        let date = if body == "Another month" {
            "2024-03-01"
        } else {
            "2024-02-29"
        };
        app.patch(format!("{list}/{}/plan", post.id))
            .json(json!({"revision": 1, "date": date}))
            .await
            .assert_redirect_to(&list);
        if body == "Trash" {
            app.post(format!("{list}/{}/trash", post.id))
                .form([("revision", "2")])
                .await
                .assert_redirect_to(&list);
        }
    }
    app.post(&other_list).form([("body", "Foreign")]).await;
    let foreign = Post::query()
        .filter(Post::body.eq("Foreign"))
        .first()
        .await?
        .expect("post");
    app.patch(format!("{other_list}/{}/plan", foreign.id))
        .json(json!({"revision": 1, "date": "2024-02-29"}))
        .await
        .assert_redirect_to(&other_list);
    let long_body = "é".repeat(201);
    app.post(&list).form([("body", long_body.as_str())]).await;
    let long_post = Post::query()
        .filter(Post::body.eq(long_body))
        .first()
        .await?
        .expect("post");
    app.patch(format!("{list}/{}/plan", long_post.id))
        .json(json!({"revision": 1, "date": "2024-02-28"}))
        .await
        .assert_redirect_to(&list);
    app.get(format!("/workspaces/{}/calendar?month=2024-02", workspace.id))
        .await
        .assert_ok()
        .assert_inertia()
        .equals(
            "days.27.plannedDrafts",
            json!([{"id": long_post.id, "body": "é".repeat(200)}]),
        );
    let expected: Vec<_> = Post::query()
        .filter(Post::workspace_id.eq(workspace.id.clone()) & Post::status.eq("draft"))
        .order_by(Post::id.asc())
        .get()
        .await?
        .into_iter()
        .filter(|post| post.body == "First" || post.body == "Second")
        .map(|post| json!({"id": post.id, "body": post.body}))
        .collect();
    assert_eq!(expected.len(), 2);
    app.get(format!("/workspaces/{}/calendar?month=2024-02", workspace.id))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("days.0.plannedDrafts", json!([]))
        .equals("days.28.plannedDrafts", json!(expected));
    Ok(())
}
