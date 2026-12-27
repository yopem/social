use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::config::accounts::Accounts;
use crate::services::accounts::{AccountProfile, SESSION_PROFILE, SESSION_SUBJECT};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        if request.path().starts_with("/preview/") {
            return Ok(Props::default());
        }
        let menu_auth_enabled = laravel::config().section::<Accounts>().enabled();
        let session = request.session().ok();
        let menu_signed_in = menu_auth_enabled
            && !request.path().starts_with("/preview/")
            && session
                .as_ref()
                .is_some_and(|session| session.get::<String>(SESSION_SUBJECT).is_some());
        let mut shared = props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            menuAuthEnabled => menu_auth_enabled,
            menuSignedIn => menu_signed_in,
        };
        if menu_signed_in {
            let profile = session
                .and_then(|session| session.get::<AccountProfile>(SESSION_PROFILE))
                .unwrap_or_default();
            shared.insert(
                "menuIdentity",
                inertia::defer(async move || Ok::<_, laravel::Error>(profile)),
            );
        }
        Ok(shared)
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("error")
    }
}
