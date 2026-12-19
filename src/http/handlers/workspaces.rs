use laravel::inertia::{self, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use nid::Nanoid;

use crate::config::accounts::Accounts;
use crate::models::workspace::Workspace;
use crate::services::accounts::SESSION_SUBJECT;

#[laravel::input(fills = Workspace)]
#[validate(anyone)]
pub struct WorkspaceInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(255), timezone)]
    pub timezone: String,
}

fn owner(session: &Session) -> laravel::Result<String> {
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
    Ok(inertia::render("workspaces", props! { workspaces })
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

pub async fn update(
    session: Session,
    Params(id): Params<String>,
    Valid(input): Valid<WorkspaceInput>,
) -> laravel::Result<Redirect> {
    let mut workspace = owned_workspace(&session, id).await?;
    update!(workspace { ..input }).await?;
    Ok(Redirect::to("/workspaces"))
}
