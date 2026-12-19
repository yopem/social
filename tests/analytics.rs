use laravel::http::client;
use laravel::testing::prelude::*;

fn analytics_enabled() -> Application {
    app::testing::configure()
        .with_envs([
            ("PUBLIC_ANALYTICS_ENABLED", "true"),
            ("PUBLIC_ANALYTICS_PRIVACY_URL", "https://example.org/privacy"),
            ("PUBLIC_GA_MEASUREMENT_ID", "G-TEST"),
            ("GA_MEASUREMENT_PROTOCOL_SECRET", "test-secret"),
            ("PUBLIC_UMAMI_SCRIPT_URL", "https://cloud.umami.is/script.js"),
            ("PUBLIC_UMAMI_WEBSITE_ID", "148e5d7f-e330-429e-b6ef-f3372927b8c2"),
        ])
        .create()
}

#[laravel::test]
async fn disabled_analytics_sends_nothing(app: Application) {
    let http = client::fake();
    app.post("/analytics/events")
        .json(json!({ "event": "page_view", "screen": "welcome" }))
        .await
        .assert_status(204);
    http.assert_nothing_sent();
}

#[laravel::test(app = analytics_enabled)]
async fn analytics_rejects_unapproved_events_and_fields(app: Application) {
    let http = client::fake();
    for body in [
        json!({"event":"other"}),
        json!({"event":"page_view"}),
        json!({"event":"page_view","screen":"account"}),
        json!({"event":"page_view","screen":"welcome","url":"/private"}),
    ] {
        app.post("/analytics/events").json(body).await.assert_status(422);
    }
    http.assert_nothing_sent();
}

#[laravel::test(app = analytics_enabled)]
async fn analytics_relays_only_welcome_page_view(app: Application) {
    let http = client::fake();
    app.post("/analytics/events")
        .json(json!({"event":"page_view","screen":"welcome"}))
        .await
        .assert_status(204);
    http.assert_sent_count(2);
    http.assert_sent(|request| {
        request
            .url()
            .starts_with("https://www.google-analytics.com/mp/collect?")
            && request.data()["events"][0]["name"] == "page_view"
            && request.data()["consent"]["ad_user_data"] == "DENIED"
    });
    http.assert_sent(|request| {
        request.url() == "https://gateway.umami.is/api/send"
            && request.data()["payload"]["url"] == "/"
            && request.data()["payload"]["hostname"] == "social"
    });
}

#[laravel::test]
async fn analytics_is_rate_limited(app: Application) {
    let http = client::fake();
    for _ in 0..60 {
        app.post("/analytics/events")
            .json(json!({"event":"page_view","screen":"welcome"}))
            .await
            .assert_status(204);
    }
    app.post("/analytics/events")
        .json(json!({"event":"page_view","screen":"welcome"}))
        .await
        .assert_status(429)
        .assert_header_present("retry-after");
    http.assert_nothing_sent();
}
