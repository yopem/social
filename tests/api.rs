use laravel::http::Method;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn the_api_limits_requests_per_ip(app: Application) {
    app.freeze_time();
    for _ in 0..60 {
        app.get("/api/version").await.assert_ok();
    }

    app.get("/api/version")
        .await
        .assert_status(429)
        .assert_header("retry-after", "1");
    app.get("/api/version").with_ip([203, 0, 113, 7]).await.assert_ok();
    app.get("/").await.assert_ok();
    app.travel(1.minutes());
    app.get("/api/version").await.assert_ok();
}

#[laravel::test]
async fn the_api_does_not_allow_cross_origin_requests(app: Application) {
    app.get("/api/version")
        .header("origin", "https://example.com")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }))
        .assert_header_missing("access-control-allow-origin")
        .assert_header_missing("access-control-allow-credentials");

    app.request(Method::OPTIONS, "/api/version")
        .header("origin", "https://example.com")
        .header("access-control-request-method", "GET")
        .header("access-control-request-headers", "authorization")
        .await
        .assert_header_missing("access-control-allow-origin")
        .assert_header_missing("access-control-allow-methods")
        .assert_header_missing("access-control-allow-headers")
        .assert_header_missing("access-control-allow-credentials");
}
