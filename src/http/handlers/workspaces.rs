use laravel::db;
use laravel::inertia::{self, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, ValidRequest};
use nid::Nanoid;

use crate::config::accounts::Accounts;
use crate::models::workspace::Workspace;
use crate::services::accounts::SESSION_SUBJECT;

pub(super) const LAST_WORKSPACE_ID: &str = "last_workspace_id";

#[laravel::input(fills = Workspace)]
#[validate(anyone)]
pub struct WorkspaceInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(255), timezone)]
    pub timezone: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct WorkspaceConfirmation {
    pub name: Option<String>,
}

pub(super) fn owner(session: &Session) -> laravel::Result<String> {
    if !laravel::config().section::<Accounts>().enabled() {
        return Ok("local".to_owned());
    }
    let subject: String = session.get(SESSION_SUBJECT).ok_or_else(|| laravel::abort(401))?;
    Ok(format!("user:{subject}"))
}

pub(super) async fn owned_workspace(session: &Session, id: String) -> laravel::Result<Workspace> {
    let owner = owner(session)?;
    Workspace::query()
        .filter(Workspace::id.eq(id) & Workspace::owner.eq(owner) & Workspace::status.eq("active"))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

pub async fn index(session: Session) -> laravel::Result<impl IntoResponse> {
    let owner = owner(&session)?;
    let workspaces = Workspace::query()
        .filter(Workspace::owner.eq(owner))
        .order_by(Workspace::id.asc())
        .get()
        .await?;
    let last_workspace_id: Option<String> = session.get(LAST_WORKSPACE_ID);
    let last_workspace_id = last_workspace_id.filter(|id| {
        workspaces
            .iter()
            .any(|workspace| workspace.id == *id && workspace.status == "active")
    });
    Ok(inertia::render(
        "workspaces",
        props! { workspaces, "lastWorkspaceId" => last_workspace_id },
    )
    .without_ssr()
    .encrypt_history(true)
    .with_header("cache-control", "no-store"))
}

pub async fn store(session: Session, Valid(input): Valid<WorkspaceInput>) -> laravel::Result<Redirect> {
    let owner = owner(&session)?;
    let id: Nanoid = Nanoid::new();
    create!(Workspace {
        id: id.to_string(),
        owner,
        status: "active",
        ..input
    })
    .await?;
    Ok(Redirect::to("/workspaces"))
}

pub async fn trash(session: Session, Params(id): Params<String>) -> laravel::Result<Redirect> {
    change_status(session, id, "active", "in_trash").await
}

pub async fn restore(session: Session, Params(id): Params<String>) -> laravel::Result<Redirect> {
    change_status(session, id, "in_trash", "active").await
}

async fn change_status(session: Session, id: String, current: &str, next: &str) -> laravel::Result<Redirect> {
    let owner = owner(&session)?;
    let changed = db::query!("UPDATE workspaces SET status = {next}, updated_at = CURRENT_TIMESTAMP WHERE id = {id} AND owner = {owner} AND status = {current}")
        .update().await?;
    if changed == 0 {
        return Err(laravel::abort(404));
    }
    Ok(Redirect::to("/workspaces"))
}

pub async fn destroy(
    session: Session,
    Params(id): Params<String>,
    input: ValidRequest<WorkspaceConfirmation>,
) -> laravel::Result<Redirect> {
    let owner = owner(&session)?;
    // Default input middleware trims strings, so read the submitted name before trimming.
    let request = input.request();
    let name = request
        .content()
        .and_then(|body| {
            if request
                .header("content-type")
                .is_some_and(|value| value.starts_with("application/json"))
            {
                serde_json::from_slice::<serde_json::Value>(body)
                    .ok()?
                    .get("name")?
                    .as_str()
                    .map(str::to_owned)
            } else {
                openidconnect::url::form_urlencoded::parse(body)
                    .find(|(key, _)| key == "name")
                    .map(|(_, value)| value.into_owned())
            }
        })
        .filter(|name| !name.contains('\0'));
    let deleted = if let Some(name) = &name {
        db::query!(
            "DELETE FROM workspaces
             WHERE id = {id} AND owner = {owner} AND status = 'in_trash' AND name = {name}
             AND EXISTS (
                 SELECT 1 FROM workspaces AS other
                 WHERE other.owner = {owner} AND other.id <> {id} AND other.status = 'active'
                 FOR SHARE
             )"
        )
        .delete()
        .await?
    } else {
        0
    };
    if deleted == 0 {
        let workspace = Workspace::query()
            .filter(Workspace::id.eq(id) & Workspace::owner.eq(owner) & Workspace::status.eq("in_trash"))
            .first()
            .await?;
        let workspace = workspace.ok_or_else(|| laravel::abort(404))?;
        let message = if name.as_deref() == Some(workspace.name.as_str()) {
            "Create or restore another workspace before deleting this one."
        } else {
            "Enter the workspace name exactly."
        };
        return Err(InvalidInput::new().with("name", message).into());
    }
    Ok(Redirect::to("/workspaces"))
}

pub async fn update(
    session: Session,
    Params(id): Params<String>,
    Valid(input): Valid<WorkspaceInput>,
) -> laravel::Result<Redirect> {
    let mut workspace = owned_workspace(&session, id).await?;
    update!(workspace { ..input }).await?;
    Ok(Redirect::to("/workspaces"))
}
