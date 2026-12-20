use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia};

use crate::http::handlers::readiness;
use crate::http::middleware::{HandleInertiaRequests, protect_response};
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .routes(|route| {
                    route.get("/health", async || "OK");
                    route.get("/ready", readiness::show);
                    route.view("/offline.html", "offline");
                })
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.append(protect_response).web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
