use laravel::db;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::{InvalidInput, ValidRequest};

use crate::http::handlers::{posts::ensure_changed, workspaces::owned_workspace};

#[laravel::input]
#[validate(anyone)]
pub struct UpdatePlan {
    #[validate(min_value(1))]
    pub revision: i64,
}

pub async fn update(
    session: Session,
    Params((workspace_id, post_id)): Params<(String, String)>,
    input: ValidRequest<UpdatePlan>,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    // Only JSON null clears a plan. Input middleware also turns empty strings into null.
    let body = input.request().content().ok_or_else(invalid_date)?;
    let body: serde_json::Value = serde_json::from_slice(body).map_err(|_| invalid_date())?;
    let date = match body.get("date") {
        Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::String(date)) => Some(parse_date(date).ok_or_else(invalid_date)?),
        _ => return Err(invalid_date()),
    };
    let workspace_id = &workspace.id;
    let revision = input.revision;
    let changed = db::query!("UPDATE posts SET planned_date = {date}, revision = revision + 1, updated_at = CURRENT_TIMESTAMP WHERE id = {post_id} AND workspace_id = {workspace_id} AND revision = {revision} AND status = 'draft'")
        .update().await?;
    ensure_changed(changed, workspace_id, &post_id).await?;
    Ok(Redirect::to(format!("/workspaces/{workspace_id}/posts")))
}

pub(super) fn parse_date(value: &str) -> Option<Date> {
    let date: Date = value.parse().ok()?;
    (date.year() >= 1 && date.to_string() == value).then_some(date)
}

fn invalid_date() -> laravel::Error {
    InvalidInput::new()
        .with("date", "Enter a date in YYYY-MM-DD format or clear the date.")
        .into()
}
