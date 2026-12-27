use laravel::config::Section;
use laravel::prelude::*;

use crate::config::accounts::Accounts;
use crate::http::oidc::{Callback, failure, private};
use crate::models::workspace::provision_default;
use crate::services::accounts::{self, LOGIN_LIFETIME, PendingLogin, SESSION_PROFILE, SESSION_SUBJECT};

const PENDING_LOGIN: &str = "yopem_login";

pub async fn create(settings: Section<Accounts>, session: Session) -> laravel::Result<impl IntoResponse> {
    let credentials = settings.credentials()?;
    let destination = if session.get::<String>(SESSION_SUBJECT).is_some() {
        "/account".to_owned()
    } else {
        let (url, login) = accounts::start(credentials)?;
        session.put(PENDING_LOGIN, login);
        url.into()
    };
    Ok(Redirect::to(destination).with_header("cache-control", "no-store"))
}

pub async fn callback(
    settings: Section<Accounts>,
    session: Session,
    Query(input): Query<Callback>,
) -> laravel::Result<impl IntoResponse> {
    let credentials = settings.credentials()?;
    let Some(login) = session.get::<PendingLogin>(PENDING_LOGIN) else {
        return Ok(failure(400));
    };
    if login.expired() {
        session.forget(PENDING_LOGIN);
        return Ok(failure(400));
    }
    if !input.matches_state(&openidconnect::CsrfToken::new(login.state.clone())) {
        return Ok(failure(400));
    }
    session.forget(PENDING_LOGIN);

    // Concurrent callbacks can read the same session before it is saved.
    let replay_store = laravel::cache::store("database")?;
    let claimed = replay_store
        .add(&format!("yopem-callback:{}", login.state), true, LOGIN_LIFETIME)
        .await?;
    if !claimed {
        return Ok(failure(400));
    }
    if input.error.is_some() {
        return Ok(failure(403));
    }
    let Some(code) = input.authorization_code() else {
        return Ok(failure(400));
    };

    let account = accounts::finish(credentials, login, code).await?;
    provision_default(&format!("user:{}", account.subject)).await?;
    session.regenerate()?;
    session.put(SESSION_SUBJECT, account.subject);
    session.put(SESSION_PROFILE, account.profile);
    Ok(private(Redirect::to("/account").into_response()))
}

pub async fn destroy(
    settings: Section<Accounts>,
    session: Session,
    inertia: laravel::inertia::Inertia,
    request: Request,
) -> laravel::Result<impl IntoResponse> {
    if !settings.enabled() {
        return Err(laravel::abort(404));
    }
    session.invalidate()?;
    laravel::inertia::clear_history()?;
    let response = if request.header("X-Inertia").is_some() {
        inertia.location("/signed-out").into_response()
    } else {
        Redirect::to("/signed-out").status(303).into_response()
    };
    Ok(private(response))
}
