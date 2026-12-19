use laravel::config;
use laravel::config::cors::{Allowed, Cors};
use laravel::time::ToSpan;

#[config::section]
fn cors() -> Cors {
    Cors {
        paths: vec!["api/*".to_owned()],
        methods: Allowed::Only(Vec::new()),
        origins: Allowed::Only(Vec::new()),
        origin_patterns: Vec::new(),
        headers: Allowed::Only(Vec::new()),
        exposed_headers: Vec::new(),
        max_age: Some(0.seconds().into()),
        credentials: false,
    }
}
