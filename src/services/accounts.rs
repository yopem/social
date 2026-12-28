use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::OnceLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use openidconnect::core::{
    CoreAuthPrompt, CoreAuthenticationFlow, CoreClient, CoreJsonWebKeySet, CoreJwsSigningAlgorithm,
    CoreProviderMetadata,
};
use openidconnect::{
    AsyncHttpClient, AuthUrl, AuthorizationCode, CsrfToken, HttpRequest, HttpResponse, IssuerUrl, Nonce,
    PkceCodeChallenge, PkceCodeVerifier, Scope, TokenResponse, reqwest,
};
use serde::{Deserialize, Serialize};

use crate::config::accounts::Credentials;

const ISSUER: &str = "https://accounts.yopem.com";
const DISCOVERY: &str = "https://accounts.yopem.com/.well-known/openid-configuration";
const AUTHORIZE: &str = "https://accounts.yopem.com/authorize";
const TOKEN: &str = "https://accounts.yopem.com/api/oidc/token";
const JWKS: &str = "https://accounts.yopem.com/.well-known/jwks.json";
pub const LOGIN_LIFETIME: Duration = Duration::from_secs(300);
pub const SESSION_SUBJECT: &str = "yopem_subject";
pub const SESSION_PROFILE: &str = "yopem_profile";

#[derive(Default, Deserialize, Serialize)]
pub struct AccountProfile {
    pub name: Option<String>,
    pub email: Option<String>,
}

pub struct VerifiedAccount {
    pub subject: String,
    pub profile: AccountProfile,
}

#[derive(Deserialize, Serialize)]
pub struct PendingLogin {
    pub state: String,
    pub automatic_return: Option<String>,
    nonce: String,
    verifier: String,
    expires_at: u64,
}

impl PendingLogin {
    pub fn expired(&self) -> bool {
        timestamp() >= self.expires_at
    }
}

pub fn start(
    credentials: Credentials,
    automatic_return: Option<String>,
) -> laravel::Result<(reqwest::Url, PendingLogin)> {
    let issuer = IssuerUrl::new(ISSUER.to_owned()).map_err(|_| laravel::abort(503))?;
    let client = CoreClient::new(credentials.client_id, issuer, CoreJsonWebKeySet::new(Vec::new()))
        .set_auth_uri(AuthUrl::new(AUTHORIZE.to_owned()).map_err(|_| laravel::abort(503))?)
        .set_redirect_uri(credentials.redirect_uri);
    let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
    let request = client
        .authorize_url(
            CoreAuthenticationFlow::AuthorizationCode,
            CsrfToken::new_random,
            Nonce::new_random,
        )
        .add_scope(Scope::new("profile".to_owned()))
        .add_scope(Scope::new("email".to_owned()))
        .set_pkce_challenge(challenge);
    let (url, state, nonce) = if automatic_return.is_some() {
        request.add_prompt(CoreAuthPrompt::None)
    } else {
        request
    }
    .url();

    Ok((
        url,
        PendingLogin {
            state: state.into_secret(),
            automatic_return,
            nonce: nonce.secret().clone(),
            verifier: verifier.into_secret(),
            expires_at: timestamp().saturating_add(LOGIN_LIFETIME.as_secs()),
        },
    ))
}

pub async fn finish(credentials: Credentials, login: PendingLogin, code: String) -> laravel::Result<VerifiedAccount> {
    let issuer = IssuerUrl::new(ISSUER.to_owned()).map_err(|_| laravel::abort(503))?;
    let http = http_client()?;
    let metadata = CoreProviderMetadata::discover_async(issuer, http)
        .await
        .map_err(|_| laravel::abort(502))?;
    if metadata.authorization_endpoint().as_str() != AUTHORIZE
        || metadata.token_endpoint().is_none_or(|url| url.as_str() != TOKEN)
        || metadata.jwks_uri().as_str() != JWKS
    {
        return Err(laravel::abort(502));
    }

    let client = CoreClient::from_provider_metadata(metadata, credentials.client_id, Some(credentials.client_secret))
        .set_redirect_uri(credentials.redirect_uri);
    let tokens = client
        .exchange_code(AuthorizationCode::new(code))
        .map_err(|_| laravel::abort(502))?
        .set_pkce_verifier(PkceCodeVerifier::new(login.verifier))
        .request_async(http)
        .await
        .map_err(|_| laravel::abort(502))?;

    let token = tokens.id_token().ok_or_else(|| laravel::abort(403))?;
    let verifier = client
        .id_token_verifier()
        .set_allowed_algs([CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256]);
    let claims = token
        .claims(&verifier, &Nonce::new(login.nonce))
        .map_err(|_| laravel::abort(403))?;
    let subject = claims.subject().as_str();
    if subject.is_empty() || subject.len() > 255 || !subject.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(laravel::abort(403));
    }
    let name = claims
        .name()
        .and_then(|names| names.get(None))
        .map(|name| name.as_str().trim())
        .filter(|name| !name.is_empty() && name.encode_utf16().count() <= 500 && !name.chars().any(char::is_control))
        .map(str::to_owned);
    let email = claims
        .email()
        .map(|email| email.as_str().trim())
        .filter(|email| !email.is_empty() && email.len() <= 254 && !email.chars().any(char::is_control))
        .map(str::to_owned);
    Ok(VerifiedAccount {
        subject: subject.to_owned(),
        profile: AccountProfile { name, email },
    })
}

fn timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

struct YopemHttp(reqwest::Client);

fn http_client() -> laravel::Result<&'static YopemHttp> {
    static HTTP: OnceLock<Result<YopemHttp, reqwest::Error>> = OnceLock::new();
    HTTP.get_or_init(|| {
        let builder = reqwest::Client::builder();
        #[cfg(test)]
        let builder = builder.no_proxy();
        builder
            .https_only(!cfg!(test))
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(8))
            .build()
            .map(YopemHttp)
    })
    .as_ref()
    .map_err(|_| laravel::abort(503))
}

impl<'a> AsyncHttpClient<'a> for YopemHttp {
    type Error = io::Error;
    type Future = Pin<Box<dyn Future<Output = io::Result<HttpResponse>> + Send + 'a>>;

    fn call(&'a self, request: HttpRequest) -> Self::Future {
        Box::pin(async move {
            if !matches!(request.uri().to_string().as_str(), DISCOVERY | TOKEN | JWKS) {
                return Err(io::Error::other("The Accounts endpoint is not allowed."));
            }
            #[cfg(test)]
            let request = oidc::loopback(request)?;
            self.0
                .call(request)
                .await
                .map_err(|_| io::Error::other("The Accounts request failed."))
        })
    }
}

#[cfg(test)]
#[path = "../../tests/oidc/mod.rs"]
mod oidc;
