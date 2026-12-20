use laravel::inertia::{self, props};
use laravel::prelude::*;

pub async fn show() -> impl IntoResponse {
    inertia::render("settings", props! {})
        .without_ssr()
        .encrypt_history(true)
        .with_header("cache-control", "no-store")
        .with_header("x-robots-tag", "noindex")
}
