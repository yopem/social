use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::services::accounts::{AccountProfile, SESSION_PROFILE, SESSION_SUBJECT};

#[derive(Serialize)]
struct Account {
    subject: String,
}

pub async fn show(session: Session) -> laravel::Result<impl IntoResponse> {
    let subject = session.get(SESSION_SUBJECT).ok_or_else(|| laravel::abort(401))?;
    let profile = session.get::<AccountProfile>(SESSION_PROFILE).unwrap_or_default();
    Ok(
        inertia::render("account", props! { account => Account { subject }, profile })
            .without_ssr()
            .encrypt_history(true)
            .with_header("cache-control", "no-store"),
    )
}
