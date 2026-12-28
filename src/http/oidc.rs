use laravel::prelude::*;
use openidconnect::CsrfToken;

#[laravel::query]
pub struct Callback {
    code: Option<String>,
    state: Option<String>,
    pub error: Option<String>,
}

impl Callback {
    pub fn matches_state(&self, expected: &CsrfToken) -> bool {
        self.state
            .as_ref()
            .is_some_and(|state| state.len() <= 256 && CsrfToken::new(state.clone()) == *expected)
    }

    pub fn authorization_code(self) -> Option<String> {
        self.code
            .filter(|code| self.error.is_none() && !code.is_empty() && code.len() <= 8192)
    }
}

pub fn document_destination(request: &Request) -> Option<&str> {
    // Chrome can send an empty destination when a service worker forwards navigation.
    if request.method() != laravel::http::Method::GET
        || request.header("sec-fetch-mode") != Some("navigate")
        || !matches!(request.header("sec-fetch-dest"), Some("document" | "empty"))
        || request.header("x-inertia").is_some()
        || request.header("sec-purpose").is_some()
        || request.header("purpose").is_some()
    {
        return None;
    }
    let uri = request.uri().path_and_query()?.as_str();
    (uri.starts_with('/') && !uri.starts_with("//") && !uri.contains('\\')).then_some(uri)
}

pub fn requires_interaction(error: &str) -> bool {
    matches!(
        error,
        "login_required" | "consent_required" | "interaction_required" | "account_selection_required"
    )
}

pub fn failure(status: u16) -> Response {
    let mut response = view("sign-in-error", ()).into_response();
    *response.status_mut() = laravel::http::StatusCode::from_u16(status).expect("valid OIDC error status");
    private(response)
}

pub fn private(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert("cache-control", "no-store".parse().expect("valid cache directive"));
    response
        .headers_mut()
        .insert("referrer-policy", "no-referrer".parse().expect("valid referrer policy"));
    response
}
