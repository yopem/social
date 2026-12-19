use laravel::config::{
    Env, Section,
    app::Environment,
    session::{Driver, Session},
};
use laravel_core::cookie::same_site::SameSite;
use openidconnect::{ClientId, ClientSecret, RedirectUrl, reqwest::Url};

use crate::config::public_url;

#[derive(Clone, Section)]
pub struct Accounts {
    #[env("AUTH_MODE")]
    mode: Option<String>,
    #[env("TINYAUTH_OIDC_CLIENTS_SOCIAL_CLIENTID")]
    client_id: Option<String>,
    #[env("TINYAUTH_OIDC_CLIENTS_SOCIAL_CLIENTSECRET")]
    client_secret: Option<String>,
    #[env("TINYAUTH_OIDC_REDIRECTURI")]
    redirect_uri: Option<String>,
}

pub struct Credentials {
    pub client_id: ClientId,
    pub client_secret: ClientSecret,
    pub redirect_uri: RedirectUrl,
}

impl Accounts {
    pub fn enabled(&self) -> bool {
        self.mode.as_deref() == Some("true")
    }

    pub fn credentials(&self) -> laravel::Result<Credentials> {
        if !self.enabled() {
            return Err(laravel::abort(404));
        }

        let client_id = self.client_id.as_ref().filter(|id| !id.trim().is_empty());
        let client_secret = self.client_secret.as_ref().filter(|secret| !secret.trim().is_empty());
        let (Some(client_id), Some(client_secret)) = (client_id, client_secret) else {
            return Err(laravel::abort(503));
        };
        let expected = public_url("/auth/callback");
        let redirect_uri = self.redirect_uri.as_deref().unwrap_or(&expected);
        let destination = Url::parse(redirect_uri).map_err(|_| laravel::abort(503))?;
        let local = matches!(laravel::config().app.env, Environment::Local | Environment::Testing)
            && matches!(destination.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
        let secure = destination.scheme() == "https" || local && destination.scheme() == "http";
        if redirect_uri != expected
            || !secure
            || destination.host_str().is_none()
            || !destination.username().is_empty()
            || destination.password().is_some()
            || destination.query().is_some()
            || destination.fragment().is_some()
            || destination.path() != "/auth/callback"
        {
            return Err(laravel::abort(503));
        }

        Ok(Credentials {
            client_id: ClientId::new(client_id.clone()),
            client_secret: ClientSecret::new(client_secret.clone()),
            redirect_uri: RedirectUrl::new(destination.into()).map_err(|_| laravel::abort(503))?,
        })
    }
}

#[laravel::config::section]
fn session(env: &Env) -> Session {
    let mut session = Session::from_env(env);
    let accounts = Accounts::from_env(env);
    // shortcut: Laravel treats blank aliases as unset; reject them when it can distinguish them.
    assert!(
        matches!(accounts.mode.as_deref(), None | Some("true" | "false" | "off")),
        "AUTH_MODE must be true, false, or off"
    );
    if accounts.enabled() {
        // Keep anonymous sessions separate from OIDC sessions.
        session.cookie = format!("__Host-{}_oidc", session.cookie);
        session.path = "/".into();
        session.domain = None;
        session.secure = Some(true);
        session.http_only = true;
        session.same_site = SameSite::Lax;
        if session.driver == Driver::Cookie {
            session.driver = Driver::Database;
        }
    }
    session
}
