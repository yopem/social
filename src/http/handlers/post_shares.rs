use laravel::db;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use nid::Nanoid;
use serde::Serialize;

use crate::config::public_url;
use crate::http::handlers::workspaces::owned_workspace;
use crate::models::{post::Post, post_share::PostShare};

#[derive(Serialize)]
struct ShareLink {
    id: String,
    url: String,
}

pub async fn index(
    session: Session,
    Params((workspace_id, post_id)): Params<(String, String)>,
) -> laravel::Result<impl IntoResponse> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    find_post(&workspace.id, &post_id).await?;
    let shares = PostShare::query()
        .filter(PostShare::post_id.eq(post_id.clone()))
        .order_by(PostShare::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|share| ShareLink {
            url: public_url(&format!("/preview/{}", share.id)),
            id: share.id,
        })
        .collect::<Vec<_>>();
    Ok(inertia::render(
        "posts/shares",
        props! { "workspaceId" => workspace.id, "postId" => post_id, shares },
    )
    .without_ssr()
    .encrypt_history(true)
    .with_header("cache-control", "no-store"))
}

pub async fn store(
    session: Session,
    Params((workspace_id, post_id)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let id: Nanoid = Nanoid::new();
    let id = id.to_string();
    let workspace_id = &workspace.id;
    let inserted = db::query!("INSERT INTO post_shares (id, post_id, created_at, updated_at) SELECT {id}, id, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP FROM posts WHERE id = {post_id} AND workspace_id = {workspace_id} AND status = 'draft' FOR UPDATE RETURNING id")
        .insert_returning().await?;
    if inserted.is_none() {
        return Err(laravel::abort(404));
    }
    Ok(shares_redirect(workspace_id, &post_id))
}

pub async fn destroy(
    session: Session,
    Params((workspace_id, post_id, share_id)): Params<(String, String, String)>,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    find_post(&workspace.id, &post_id).await?;
    let deleted = PostShare::query()
        .filter(PostShare::id.eq(share_id) & PostShare::post_id.eq(post_id.clone()))
        .delete()
        .await?;
    if deleted == 0 {
        return Err(laravel::abort(404));
    }
    Ok(shares_redirect(&workspace.id, &post_id))
}

pub async fn show(Params(token): Params<String>) -> laravel::Result<impl IntoResponse> {
    let body = db::query!("SELECT posts.body FROM post_shares JOIN posts ON posts.id = post_shares.post_id JOIN workspaces ON workspaces.id = posts.workspace_id WHERE post_shares.id = {token} AND posts.status = 'draft' AND workspaces.status = 'active'")
        .scalar::<String>()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(inertia::render("preview", props! { body }))
}

async fn find_post(workspace_id: &str, post_id: &str) -> laravel::Result<Post> {
    Post::query()
        .filter(Post::workspace_id.eq(workspace_id.to_owned()) & Post::id.eq(post_id.to_owned()))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

fn shares_redirect(workspace_id: &str, post_id: &str) -> Redirect {
    Redirect::to(format!("/workspaces/{workspace_id}/posts/{post_id}/shares"))
}
