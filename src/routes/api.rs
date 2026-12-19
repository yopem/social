use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route
        .get("/version", async || Json(json!({ "laravel": laravel::VERSION })))
        .middleware(Throttle::per_minute(60).bucket("api-version"));
}
