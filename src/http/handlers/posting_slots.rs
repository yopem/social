use laravel::db;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use nid::Nanoid;

use crate::http::handlers::workspaces::owned_workspace;
use crate::models::posting_slot::PostingSlot;

#[laravel::input]
#[validate(anyone)]
pub struct SlotInput {
    #[validate(min_value(0), max_value(6))]
    pub weekday: i64,
    #[validate(required)]
    pub time: String,
    #[validate(required)]
    pub status: String,
}

impl SlotInput {
    fn check(&self) -> laravel::Result<()> {
        let bytes = self.time.as_bytes();
        if bytes.len() != 5
            || bytes[2] != b':'
            || ![bytes[0], bytes[1], bytes[3], bytes[4]].iter().all(u8::is_ascii_digit)
            || &bytes[0..2] > b"23".as_slice()
            || &bytes[3..5] > b"59".as_slice()
        {
            return Err(InvalidInput::new().with("time", "Enter a time in HH:MM format.").into());
        }
        if self.status != "active" && self.status != "draft" {
            return Err(InvalidInput::new().with("status", "Select active or draft.").into());
        }
        Ok(())
    }
}

pub async fn index(session: Session, Params(workspace_id): Params<String>) -> laravel::Result<impl IntoResponse> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let slots = PostingSlot::query()
        .filter(PostingSlot::workspace_id.eq(workspace.id.clone()))
        .order_by(PostingSlot::weekday.asc())
        .order_by(PostingSlot::time.asc())
        .order_by(PostingSlot::id.asc())
        .get()
        .await?;
    Ok(inertia::render("posting-slots", props! { workspace, slots })
        .without_ssr()
        .encrypt_history(true)
        .with_header("cache-control", "no-store"))
}

pub async fn store(
    session: Session,
    Params(workspace_id): Params<String>,
    Valid(input): Valid<SlotInput>,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    input.check()?;
    let id: Nanoid = Nanoid::new();
    let id = id.to_string();
    let workspace_id = &workspace.id;
    let weekday = input.weekday;
    let time = &input.time;
    let status = &input.status;
    let result = db::query!("INSERT INTO posting_slots (id, workspace_id, weekday, time, status, created_at, updated_at) VALUES ({id}, {workspace_id}, {weekday}, {time}, {status}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)").insert().await;
    duplicate_error(result)?;
    Ok(list_redirect(workspace_id))
}

pub async fn update(
    session: Session,
    Params(id): Params<String>,
    Valid(input): Valid<SlotInput>,
) -> laravel::Result<Redirect> {
    let slot = owned_slot(&session, &id).await?;
    input.check()?;
    let weekday = input.weekday;
    let time = &input.time;
    let status = &input.status;
    let workspace_id = &slot.workspace_id;
    let result = db::query!("UPDATE posting_slots SET weekday = {weekday}, time = {time}, status = {status}, updated_at = CURRENT_TIMESTAMP WHERE id = {id} AND workspace_id = {workspace_id} AND status <> 'in_trash'").update().await;
    let changed = duplicate_error(result)?;
    ensure_changed(changed)?;
    Ok(list_redirect(workspace_id))
}

pub async fn trash(session: Session, Params(id): Params<String>) -> laravel::Result<Redirect> {
    change_status(session, id, true).await
}

pub async fn restore(session: Session, Params(id): Params<String>) -> laravel::Result<Redirect> {
    change_status(session, id, false).await
}

async fn change_status(session: Session, id: String, trash: bool) -> laravel::Result<Redirect> {
    let slot = owned_slot(&session, &id).await?;
    let workspace_id = &slot.workspace_id;
    let result = if trash {
        db::query!("UPDATE posting_slots SET status = 'in_trash', updated_at = CURRENT_TIMESTAMP WHERE id = {id} AND workspace_id = {workspace_id} AND status <> 'in_trash'").update().await
    } else {
        db::query!("UPDATE posting_slots SET status = 'draft', updated_at = CURRENT_TIMESTAMP WHERE id = {id} AND workspace_id = {workspace_id} AND status = 'in_trash'").update().await
    };
    let changed = duplicate_error(result)?;
    ensure_changed(changed)?;
    Ok(list_redirect(workspace_id))
}

pub async fn destroy(session: Session, Params(id): Params<String>) -> laravel::Result<Redirect> {
    let slot = owned_slot(&session, &id).await?;
    let workspace_id = &slot.workspace_id;
    let changed = db::query!(
        "DELETE FROM posting_slots WHERE id = {id} AND workspace_id = {workspace_id} AND status = 'in_trash'"
    )
    .delete()
    .await?;
    ensure_changed(changed)?;
    Ok(list_redirect(workspace_id))
}

async fn owned_slot(session: &Session, id: &str) -> laravel::Result<PostingSlot> {
    let slot = PostingSlot::query()
        .filter(PostingSlot::id.eq(id.to_owned()))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    owned_workspace(session, slot.workspace_id.clone()).await?;
    Ok(slot)
}

fn duplicate_error<T>(result: laravel::Result<T>) -> laravel::Result<T> {
    match result {
        Err(error) if db::is_unique_violation(&error) => Err(InvalidInput::new()
            .with("time", "A slot already exists for this day and time.")
            .into()),
        other => other,
    }
}

fn ensure_changed(changed: u64) -> laravel::Result<()> {
    if changed == 0 {
        return Err(InvalidInput::new()
            .with("status", "This slot cannot perform this action. Reload and try again.")
            .into());
    }
    Ok(())
}

fn list_redirect(workspace_id: &str) -> Redirect {
    Redirect::to(format!("/workspaces/{workspace_id}/slots"))
}
