use laravel::db;
use laravel::inertia::{self, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{InvalidInput, Sometimes, ValidRequest};
use nid::Nanoid;

use crate::http::handlers::{post_plans::parse_date, workspaces::owned_workspace};
use crate::models::post::Post;

#[laravel::input]
#[validate(anyone)]
pub struct StorePost {
    #[validate(required)]
    pub body: String,
    #[serde(rename = "planDate")]
    pub plan_date: Sometimes<Option<String>>,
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
    pub filter: Option<String>,
}

pub async fn index(
    session: Session,
    Params(workspace_id): Params<String>,
    Query(query): Query<PostList>,
    request: Request,
) -> laravel::Result<impl IntoResponse> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let url = request.full_url();
    let raw_query = url.split_once('?').map_or("", |(_, query)| query);
    let invalid_status = || {
        InvalidInput::new()
            .with("status", "Choose all posts, drafts, or trash.")
            .into()
    };
    let legacy_status = if query.filter.as_deref() == Some("trash") {
        "in_trash"
    } else {
        "all"
    };
    let status = single_query_value(raw_query, "status", invalid_status)?;
    let status = status.as_deref().unwrap_or(legacy_status);
    let plan_date = single_query_value(raw_query, "planDate", invalid_plan_date)?
        .map(|value| parse_date(&value).ok_or_else(invalid_plan_date))
        .transpose()?;
    let posts = Post::query().filter(Post::workspace_id.eq(&workspace.id));
    let posts = match status {
        "draft" | "in_trash" => posts.filter(Post::status.eq(status)),
        "all" => posts,
        _ => return Err(invalid_status()),
    }
    .order_by(Post::id.asc())
    .get()
    .await?;
    let (draft_count, trash_count) = match status {
        "draft" => (posts.len() as u64, post_count(&workspace.id, "in_trash").await?),
        "in_trash" => (post_count(&workspace.id, "draft").await?, posts.len() as u64),
        _ => {
            let drafts = posts.iter().filter(|post| post.status == "draft").count();
            (drafts as u64, (posts.len() - drafts) as u64)
        }
    };
    let created = query
        .created
        .filter(|id| posts.iter().any(|post| post.id == *id && post.status == "draft"));
    Ok(
        inertia::render("posts/index", props! { workspace, posts, "createdPostId" => created, "statusFilter" => status, "planDate" => plan_date, "draftCount" => draft_count, "trashCount" => trash_count })
            .without_ssr()
            .encrypt_history(true)
            .with_header("cache-control", "no-store"),
    )
}

pub async fn store(
    session: Session,
    Params(workspace_id): Params<String>,
    input: ValidRequest<StorePost>,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let (input, request) = input.into_parts();
    let planned_date = match input.plan_date {
        Sometimes::Missing => None,
        Sometimes::Present(_) => Some(submitted_plan_date(&request)?),
    };
    let id: Nanoid = Nanoid::new();
    create!(Post {
        id: id.to_string(),
        workspace_id: workspace.id.clone(),
        body: input.body,
        planned_date,
        status: "draft",
        revision: 1,
    })
    .await?;
    // Keep the new ID with this redirect. Concurrent tabs share the same session.
    Ok(Redirect::to(format!("/workspaces/{}/posts?created={id}", workspace.id)))
}

fn single_query_value(
    query: &str,
    key: &str,
    invalid: impl FnOnce() -> laravel::Error,
) -> laravel::Result<Option<String>> {
    let mut values = openidconnect::url::form_urlencoded::parse(query.as_bytes())
        .filter_map(|(name, value)| (name == key).then_some(value));
    let value = values.next().map(|value| value.into_owned());
    if values.next().is_some() {
        return Err(invalid());
    }
    Ok(value)
}

async fn post_count(workspace_id: &str, status: &str) -> laravel::Result<u64> {
    Post::query()
        .filter(Post::workspace_id.eq(workspace_id) & Post::status.eq(status))
        .count()
        .await
}

fn submitted_plan_date(request: &Request) -> laravel::Result<Date> {
    // Read the original value because input middleware trims whitespace.
    let body = request.content().ok_or_else(invalid_plan_date)?;
    let body: serde_json::Value = serde_json::from_slice(body).map_err(|_| invalid_plan_date())?;
    body.get("planDate")
        .and_then(serde_json::Value::as_str)
        .and_then(parse_date)
        .ok_or_else(invalid_plan_date)
}

fn invalid_plan_date() -> laravel::Error {
    InvalidInput::new()
        .with("planDate", "Enter a date in YYYY-MM-DD format.")
        .into()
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

#[derive(db::FromRow)]
struct DraftImageId {
    id: String,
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
            let images = db::query!(tx, "SELECT id FROM post_images WHERE post_id = {post_id}")
                .select_as::<DraftImageId>().await?;
            for image in images {
                let source_image = image.id;
                let copied_image: Nanoid = Nanoid::new();
                let copied_image = copied_image.to_string();
                db::query!(tx, "INSERT INTO post_images (id, post_id, position, alt_text, mime_type, bytes) SELECT {copied_image}, {id}, position, alt_text, mime_type, bytes FROM post_images WHERE id = {source_image} AND post_id = {post_id}")
                    .insert().await?;
            }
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
