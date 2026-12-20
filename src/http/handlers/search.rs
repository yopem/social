use laravel::db;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::http::handlers::workspaces::owner;

#[laravel::query]
pub struct SearchQuery {
    #[validate(max_length(100))]
    pub q: Option<String>,
}

#[derive(db::FromRow, Serialize)]
struct WorkspaceResult {
    id: String,
    name: String,
}

#[derive(db::FromRow, Serialize)]
struct DraftResult {
    id: String,
    workspace_id: String,
    workspace_name: String,
    body: String,
}

pub async fn index(session: Session, Query(input): Query<SearchQuery>) -> laravel::Result<impl IntoResponse> {
    let owner = owner(&session)?;
    let query = input.q.unwrap_or_default().trim().to_owned();
    if query.contains('\0') {
        return Err(laravel::abort(400));
    }
    let (workspaces, drafts) = if query.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        let workspaces = db::query!(
            "SELECT id, name FROM workspaces
             WHERE owner = {owner} AND status = 'active'
               AND position(lower({query}::text) in lower(name)) > 0
             ORDER BY name, id LIMIT 20"
        )
        .select_as::<WorkspaceResult>()
        .await?;
        let drafts = db::query!(
            "SELECT posts.id, posts.workspace_id, workspaces.name AS workspace_name,
                    left(posts.body, 240) AS body
             FROM posts JOIN workspaces ON workspaces.id = posts.workspace_id
             WHERE workspaces.owner = {owner} AND workspaces.status = 'active'
               AND posts.status = 'draft'
               AND position(lower({query}::text) in lower(posts.body)) > 0
             ORDER BY posts.updated_at DESC, posts.id ASC LIMIT 20"
        )
        .select_as::<DraftResult>()
        .await?;
        (workspaces, drafts)
    };
    Ok(inertia::render("search", props! { query, workspaces, drafts })
        .without_ssr()
        .encrypt_history(true)
        .with_header("cache-control", "no-store"))
}
