use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::config::accounts::Accounts;
use crate::services::accounts::SESSION_SUBJECT;

#[middleware]
pub async fn require_account(request: Request, next: Next) -> laravel::Result<Response> {
    laravel::config().section::<Accounts>().credentials()?;
    let session = request.session()?;
    if session.get::<String>(SESSION_SUBJECT).is_some() {
        return Ok(next.run(request).await);
    }

    if request.header("x-inertia").is_some() {
        return Ok(laravel::inertia::location("/auth/login")?.into_response());
    }
    Ok(Redirect::to("/auth/login").into_response())
}
