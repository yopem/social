use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    account, analytics, calendar, dashboard, post_checks, post_images, post_plans, post_shares, post_threads,
    posting_slots, posts, search, service_worker, session, settings, site_index, welcome, workspaces,
};
use crate::http::middleware::{require_account, workspace_access};

pub fn routes(route: &mut Router) {
    route
        .get("/", welcome::show)
        .middleware(session::check_accounts)
        .middleware(Throttle::per_minute(60).bucket("welcome"));
    route
        .post("/analytics/events", analytics::store)
        .middleware(Throttle::per_minute(60).bucket("analytics"));
    route.get("/sw.js", service_worker::show);
    route.get("/robots.txt", site_index::robots);
    route.get("/sitemap.xml", site_index::sitemap);
    route.get("/account", account::show).middleware(require_account);
    route.get("/preview/{token}", post_shares::show);
    route.get("/search", search::index).middleware(workspace_access);
    route.get("/settings", settings::show).middleware(workspace_access);
    route
        .get("/workspaces/{workspace}/calendar", calendar::index)
        .middleware(workspace_access);
    route
        .post("/workspaces/{workspace}/onboarding", dashboard::onboarding)
        .middleware(workspace_access);
    route.get("/workspaces", workspaces::index).middleware(workspace_access);
    route
        .get("/workspaces/{workspace}", dashboard::show)
        .middleware(workspace_access);
    route
        .post("/workspaces", workspaces::store)
        .middleware(workspace_access);
    route
        .patch("/workspaces/{id}", workspaces::update)
        .middleware(workspace_access);
    route
        .post("/workspaces/{id}/trash", workspaces::trash)
        .middleware(workspace_access);
    route
        .post("/workspaces/{id}/restore", workspaces::restore)
        .middleware(workspace_access);
    route
        .delete("/workspaces/{id}", workspaces::destroy)
        .middleware(workspace_access);
    route
        .prefix("/workspaces/{workspace}")
        .middleware(workspace_access)
        .group(|route| {
            route.get("/slots", posting_slots::index);
            route.post("/slots", posting_slots::store);
            route.get("/posts", posts::index);
            route.post("/posts", posts::store);
            route.patch("/posts/{post}", posts::update);
            route.patch("/posts/{post}/plan", post_plans::update);
            route.post("/posts/{post}/duplicate", posts::duplicate);
            route.post("/posts/{post}/trash", posts::trash);
            route.post("/posts/{post}/restore", posts::restore);
            route.delete("/posts/{post}", posts::destroy);
            route.get("/posts/{post}/check", post_checks::show);
            route.get("/posts/{post}/images", post_images::index);
            route
                .post("/posts/{post}/images", post_images::store)
                .middleware(Throttle::per_minute(12).bucket("draft-image-upload"));
            route.get("/posts/{post}/images/{image}", post_images::show);
            route.patch("/posts/{post}/images/{image}", post_images::update);
            route.delete("/posts/{post}/images/{image}", post_images::destroy);
            route.get("/posts/{post}/thread", post_threads::show);
            route.put("/posts/{post}/thread", post_threads::update);
            route.get("/posts/{post}/shares", post_shares::index);
            route.post("/posts/{post}/shares", post_shares::store);
            route.delete("/posts/{post}/shares/{share}", post_shares::destroy);
        });
    route
        .prefix("/slots/{slot}")
        .middleware(workspace_access)
        .group(|route| {
            route.post("/trash", posting_slots::trash);
            route.post("/restore", posting_slots::restore);
        });
    route
        .patch("/slots/{slot}", posting_slots::update)
        .middleware(workspace_access);
    route
        .delete("/slots/{slot}", posting_slots::destroy)
        .middleware(workspace_access);
    route
        .get("/auth/login", session::create)
        .middleware(Throttle::per_minute(12).bucket("oidc-login"));
    route
        .get("/auth/callback", session::callback)
        .middleware(Throttle::per_minute(12).bucket("oidc-callback"));
    route.post("/auth/logout", session::destroy);
    route.view("/signed-out", "signed-out");

    route.fallback(async || laravel::abort(404));
}
