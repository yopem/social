use laravel::db;
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::http::handlers::workspaces::owned_workspace;
#[derive(db::FromRow)]
struct Entry {
    body: String,
}

pub async fn show(
    session: Session,
    Params((workspace_id, post_id)): Params<(String, String)>,
) -> laravel::Result<impl IntoResponse> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let workspace_id = &workspace.id;
    let entries = db::transaction(async |tx| {
        let post = db::query!(tx, "SELECT body FROM posts WHERE id = {post_id} AND workspace_id = {workspace_id} AND status = 'draft' FOR SHARE")
            .select_one_as::<Entry>().await?
            .ok_or_else(|| laravel::abort(404))?;
        let replies = db::query!(tx, "SELECT body FROM post_replies WHERE post_id = {post_id} ORDER BY position")
            .select_as::<Entry>().await?;
        Ok(std::iter::once(post).chain(replies).map(|entry| entry.body).collect::<Vec<_>>())
    }).await?;
    Ok(
        inertia::render("posts/check", props! { "workspaceId" => workspace.id, entries })
            .without_ssr()
            .encrypt_history(true)
            .with_header("cache-control", "no-store"),
    )
}
