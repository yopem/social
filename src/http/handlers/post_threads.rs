use laravel::db;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::http::handlers::{posts::ensure_changed, workspaces::owned_workspace};

#[laravel::input]
#[validate(anyone)]
pub struct UpdateThread {
    #[validate(min_value(1))]
    pub revision: i64,
    pub replies: Vec<String>,
}

#[derive(db::FromRow)]
struct ThreadDraft {
    revision: i64,
    body: String,
}

#[derive(db::FromRow)]
struct Reply {
    body: String,
}

pub async fn show(
    session: Session,
    Params((workspace_id, post_id)): Params<(String, String)>,
) -> laravel::Result<impl IntoResponse> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let workspace_id = &workspace.id;
    let (draft, replies) = db::transaction(async |tx| {
        let draft = db::query!(tx, "SELECT revision, body FROM posts WHERE id = {post_id} AND workspace_id = {workspace_id} AND status = 'draft' FOR SHARE")
            .select_one_as::<ThreadDraft>().await?
            .ok_or_else(|| laravel::abort(404))?;
        let replies = db::query!(tx, "SELECT body FROM post_replies WHERE post_id = {post_id} ORDER BY position")
            .select_as::<Reply>().await?
            .into_iter().map(|reply| reply.body).collect::<Vec<_>>();
        Ok((draft, replies))
    }).await?;
    Ok(inertia::render(
        "posts/thread",
        props! {
            "workspaceId" => workspace.id,
            "postId" => post_id,
            "revision" => draft.revision,
            "firstEntry" => draft.body,
            replies
        },
    )
    .without_ssr()
    .encrypt_history(true)
    .with_header("cache-control", "no-store"))
}

pub async fn update(
    session: Session,
    Params((workspace_id, post_id)): Params<(String, String)>,
    Valid(input): Valid<UpdateThread>,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    if input.replies.len() > 24 {
        return Err(InvalidInput::new().with("replies", "Add up to 24 follow-ups.").into());
    }
    for (index, reply) in input.replies.iter().enumerate() {
        let message = if reply.trim().is_empty() {
            "Enter text for this follow-up."
        } else if reply.len() > 10_000 {
            "Use at most 10,000 UTF-8 bytes."
        } else if reply.contains('\0') {
            "Remove null characters from this follow-up."
        } else {
            continue;
        };
        return Err(InvalidInput::new().with(format!("replies.{index}"), message).into());
    }
    let workspace_id = &workspace.id;
    let revision = input.revision;
    let changed = db::transaction(async |tx| {
        let changed = db::query!(tx, "UPDATE posts SET revision = revision + 1, updated_at = CURRENT_TIMESTAMP WHERE id = {post_id} AND workspace_id = {workspace_id} AND revision = {revision} AND status = 'draft'")
            .update().await?;
        if changed == 0 {
            return Ok(changed);
        }
        db::query!(tx, "DELETE FROM post_replies WHERE post_id = {post_id}").delete().await?;
        for (position, body) in input.replies.iter().enumerate() {
            let position = i64::try_from(position).map_err(|_| laravel::abort(400))?;
            db::query!(tx, "INSERT INTO post_replies (post_id, position, body) VALUES ({post_id}, {position}, {body})").insert().await?;
        }
        Ok(changed)
    }).await?;
    ensure_changed(changed, workspace_id, &post_id).await?;
    Ok(Redirect::to(format!(
        "/workspaces/{workspace_id}/posts/{post_id}/thread"
    )))
}
