use std::time::Duration;

use laravel::db;
use laravel::prelude::*;

pub async fn show() -> Response {
    match tokio::time::timeout(Duration::from_secs(2), db::query!("SELECT 1").select_one()).await {
        Ok(Ok(Some(_))) => "Ready".into_response(),
        _ => "Database unavailable".with_status(StatusCode::SERVICE_UNAVAILABLE),
    }
    .with_header("cache-control", "no-store")
    .with_header("x-robots-tag", "noindex")
}
