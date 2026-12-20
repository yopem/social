use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::http::handlers::workspaces::owned_workspace;
use crate::models::post::Post;

pub async fn show(
    session: Session,
    Params((workspace_id, post_id)): Params<(String, String)>,
) -> laravel::Result<impl IntoResponse> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let post = Post::query()
        .filter(
            Post::workspace_id.eq(workspace.id.clone()) & Post::id.eq(post_id) & Post::status.eq("draft".to_owned()),
        )
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(inertia::render(
        "posts/check",
        props! { "workspaceId" => workspace.id, "body" => post.body },
    )
    .without_ssr()
    .encrypt_history(true)
    .with_header("cache-control", "no-store"))
}
