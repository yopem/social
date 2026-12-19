use laravel::http::File;
use laravel::prelude::*;

pub async fn show() -> impl IntoResponse {
    File::new("public/build/sw.js")
        .content_type("text/javascript; charset=utf-8")
        .with_header("cache-control", "no-cache")
        .with_header("service-worker-allowed", "/")
}
