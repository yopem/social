use laravel::db;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::http::handlers::workspaces::{LAST_WORKSPACE_ID, owned_workspace};
use crate::models::{post::Post, posting_slot::PostingSlot, workspace::Workspace};

#[laravel::input]
#[validate(anyone)]
pub struct OnboardingInput {
    #[validate(required)]
    pub state: String,
}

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

    let slot_count = PostingSlot::query()
        .filter(PostingSlot::workspace_id.eq(workspace.id.clone()) & PostingSlot::status.eq("active"))
        .count()
        .await?;
    let workspace_id = &workspace.id;
    let dismissed = db::query!("SELECT workspace_id FROM dismissed_onboarding WHERE workspace_id = {workspace_id}")
        .scalar::<String>()
        .await?
        .is_some();
    let onboarding = serde_json::json!({
        "workspace": true,
        "draft": draft_count > 0,
        "slot": slot_count > 0,
        "dismissed": dismissed,
    });

    session.put(LAST_WORKSPACE_ID, &workspace.id);
    Ok(inertia::render(
        "dashboard",
        props! {
            workspace,
            workspaces,
            "recentPosts" => recent_posts,
            "draftCount" => draft_count,
            "trashCount" => trash_count,
            onboarding,
        },
    )
    .without_ssr()
    .encrypt_history(true)
    .with_header("cache-control", "no-store"))
}

pub async fn onboarding(
    session: Session,
    Params(id): Params<String>,
    Valid(input): Valid<OnboardingInput>,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, id).await?;
    let workspace_id = &workspace.id;
    match input.state.as_str() {
        "dismissed" => {
            db::query!("INSERT INTO dismissed_onboarding (workspace_id) SELECT id FROM workspaces WHERE id = {workspace_id} AND status = 'active' ON CONFLICT (workspace_id) DO NOTHING")
                .insert().await?;
        }
        "open" => {
            db::query!("DELETE FROM dismissed_onboarding WHERE workspace_id = {workspace_id}")
                .delete()
                .await?;
        }
        _ => return Err(InvalidInput::new().with("state", "Select open or dismissed.").into()),
    }
    Ok(Redirect::to(format!("/workspaces/{workspace_id}")))
}
