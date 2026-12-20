use laravel::db;
use laravel::inertia::{self, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use nid::Nanoid;

use crate::http::handlers::workspaces::owned_workspace;
use crate::models::post::Post;

#[laravel::input(fills = Post)]
#[validate(anyone)]
pub struct StorePost {
    #[validate(required)]
    pub body: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdatePost {
    #[validate(required)]
    pub body: String,
    #[validate(min_value(1))]
    pub revision: i64,
}

#[laravel::input]
#[validate(anyone)]
pub struct PostRevision {
    #[validate(min_value(1))]
    pub revision: i64,
}

#[laravel::query]
pub struct PostList {
    #[validate(max_length(255))]
    pub created: Option<String>,
}

pub async fn index(
    session: Session,
    Params(workspace_id): Params<String>,
    Query(query): Query<PostList>,
) -> laravel::Result<impl IntoResponse> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let posts = Post::query()
        .filter(Post::workspace_id.eq(workspace.id.clone()))
        .order_by(Post::id.asc())
        .get()
        .await?;
    let created = query
        .created
        .filter(|id| posts.iter().any(|post| post.id == *id && post.status == "draft"));
    Ok(
        inertia::render("posts/index", props! { workspace, posts, "createdPostId" => created })
            .without_ssr()
            .encrypt_history(true)
            .with_header("cache-control", "no-store"),
    )
}

pub async fn store(
    session: Session,
    Params(workspace_id): Params<String>,
    Valid(input): Valid<StorePost>,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let id: Nanoid = Nanoid::new();
    create!(Post {
        id: id.to_string(),
        workspace_id: workspace.id.clone(),
        status: "draft",
        revision: 1,
        ..input
    })
    .await?;
    // Keep the new ID with this redirect. Concurrent tabs share the same session.
    Ok(Redirect::to(format!("/workspaces/{}/posts?created={id}", workspace.id)))
}

pub async fn update(
    session: Session,
    Params((workspace_id, post_id)): Params<(String, String)>,
    Valid(input): Valid<UpdatePost>,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let revision = input.revision;
    let body = input.body;
    let workspace_id = &workspace.id;
    let changed = db::query!("UPDATE posts SET body = {body}, revision = revision + 1, updated_at = CURRENT_TIMESTAMP WHERE id = {post_id} AND workspace_id = {workspace_id} AND revision = {revision} AND status = 'draft'")
        .update().await?;
    ensure_changed(changed, &workspace.id, &post_id).await?;
    Ok(list_redirect(&workspace.id))
}

pub async fn duplicate(
    session: Session,
    Params((workspace_id, post_id)): Params<(String, String)>,
    Valid(input): Valid<PostRevision>,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let id: Nanoid = Nanoid::new();
    let id = id.to_string();
    let revision = input.revision;
    let workspace_id = &workspace.id;
    let inserted = db::transaction(async |tx| {
        let inserted = db::query!(tx, "INSERT INTO posts (id, workspace_id, body, status, revision, created_at, updated_at) SELECT {id}, workspace_id, body, 'draft', 1, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP FROM posts WHERE id = {post_id} AND workspace_id = {workspace_id} AND revision = {revision} FOR UPDATE RETURNING id")
            .insert_returning().await?;
        if inserted.is_some() {
            db::query!(tx, "INSERT INTO post_replies (post_id, position, body) SELECT {id}, position, body FROM post_replies WHERE post_id = {post_id}")
                .insert().await?;
        }
        Ok(inserted)
    }).await?;
    ensure_changed(u64::from(inserted.is_some()), workspace_id, &post_id).await?;
    Ok(list_redirect(workspace_id))
}

pub async fn trash(
    session: Session,
    Params((workspace_id, post_id)): Params<(String, String)>,
    Valid(input): Valid<PostRevision>,
) -> laravel::Result<Redirect> {
    change_status(session, workspace_id, post_id, input.revision, "draft", "in_trash").await
}

pub async fn restore(
    session: Session,
    Params((workspace_id, post_id)): Params<(String, String)>,
    Valid(input): Valid<PostRevision>,
) -> laravel::Result<Redirect> {
    change_status(session, workspace_id, post_id, input.revision, "in_trash", "draft").await
}

pub async fn destroy(
    session: Session,
    Params((workspace_id, post_id)): Params<(String, String)>,
    Valid(input): Valid<PostRevision>,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let workspace_id = &workspace.id;
    let revision = input.revision;
    let changed = db::query!("DELETE FROM posts WHERE id = {post_id} AND workspace_id = {workspace_id} AND revision = {revision} AND status = 'in_trash'")
        .delete().await?;
    ensure_changed(changed, workspace_id, &post_id).await?;
    Ok(list_redirect(workspace_id))
}

async fn change_status(
    session: Session,
    workspace_id: String,
    post_id: String,
    revision: i64,
    current_status: &str,
    next_status: &str,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let workspace_id = &workspace.id;
    let changed = db::query!("UPDATE posts SET status = {next_status}, revision = revision + 1, updated_at = CURRENT_TIMESTAMP WHERE id = {post_id} AND workspace_id = {workspace_id} AND revision = {revision} AND status = {current_status}")
        .update().await?;
    ensure_changed(changed, workspace_id, &post_id).await?;
    Ok(list_redirect(workspace_id))
}

pub(super) async fn ensure_changed(changed: u64, workspace_id: &str, post_id: &str) -> laravel::Result<()> {
    if changed == 0 {
        let post = Post::query()
            .filter(Post::workspace_id.eq(workspace_id.to_owned()) & Post::id.eq(post_id.to_owned()))
            .first()
            .await?;
        if post.is_none() {
            return Err(laravel::abort(404));
        }
        return Err(InvalidInput::new()
            .with(
                "revision",
                "This draft has changed or cannot perform this action. Reload and try again.",
            )
            .into());
    }
    Ok(())
}

fn list_redirect(workspace_id: &str) -> Redirect {
    Redirect::to(format!("/workspaces/{workspace_id}/posts"))
}
