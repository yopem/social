use laravel::http::{Next, middleware};
use laravel::prelude::*;

// Inertia progress and the artwork use inline styles. Scripts do not.
fn content_security_policy() -> &'static str {
    "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self'; worker-src 'self'; manifest-src 'self'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'"
}

#[middleware]
pub async fn protect_response(request: Request, next: Next) -> Response {
    let auth_path = request.path().starts_with("/auth/");
    let referrer_policy = if auth_path {
        "no-referrer"
    } else {
        "strict-origin-when-cross-origin"
    };
    let response = next
        .run(request)
        .await
        .with_header("x-frame-options", "DENY")
        .with_header("referrer-policy", referrer_policy)
        .with_header(
            "permissions-policy",
            "camera=(), geolocation=(), microphone=(), payment=(), usb=()",
        );
    let response = if auth_path {
        response.with_header("cache-control", "no-store")
    } else {
        response
    };

    if laravel::config().app.env.is_local() {
        return response;
    }
    response.with_header("content-security-policy", content_security_policy())
}
