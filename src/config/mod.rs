pub mod accounts;
pub(crate) mod analytics;
mod cors;
mod database;
pub mod services;

pub(crate) fn public_url(path: &str) -> String {
    format!("{}{}", laravel::config().app.url.trim_end_matches('/'), path)
}
