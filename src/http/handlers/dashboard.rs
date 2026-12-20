use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::http::handlers::workspaces::owned_workspace;
use crate::models::{post::Post, workspace::Workspace};

pub async fn show(session: Session, Params(id): Params<String>) -> laravel::Result<impl IntoResponse> {
    let workspace = owned_workspace(&session, id).await?;
    let workspaces = Workspace::query()
        .filter(Workspace::owner.eq(workspace.owner.clone()) & Workspace::status.eq("active"))
        .order_by(Workspace::id.asc())
        .get()
        .await?;
    let recent_posts = Post::query()
        .filter(Post::workspace_id.eq(workspace.id.clone()) & Post::status.eq("draft"))
        .order_by(Post::updated_at.desc())
        .order_by(Post::id.asc())
        .limit(5)
        .get()
        .await?;
    let draft_count = Post::query()
        .filter(Post::workspace_id.eq(workspace.id.clone()) & Post::status.eq("draft"))
        .count()
        .await?;
    let trash_count = Post::query()
        .filter(Post::workspace_id.eq(workspace.id.clone()) & Post::status.eq("in_trash"))
        .count()
        .await?;

    Ok(inertia::render(
        "dashboard",
        props! {
            workspace,
            workspaces,
            "recentPosts" => recent_posts,
            "draftCount" => draft_count,
            "trashCount" => trash_count,
        },
    )
    .without_ssr()
    .encrypt_history(true)
    .with_header("cache-control", "no-store"))
}
