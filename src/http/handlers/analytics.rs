use std::sync::LazyLock;

use laravel::http::{NoContent, client};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::validation::invalid;
use openidconnect::CsrfToken;
use reqwest::{Url, redirect, retry};
use serde_json::json;

use crate::config::analytics::Analytics;

static PROVIDERS: LazyLock<client::Client> = LazyLock::new(|| {
    client::Client::new()
        .configure_transport(|transport| transport.redirect(redirect::Policy::none()).retry(retry::never()))
});

#[laravel::input]
#[validate(anyone)]
#[serde(deny_unknown_fields)]
pub struct AnalyticsEvent {
    event: String,
    screen: String,
}

pub async fn store(session: Session, Valid(input): Valid<AnalyticsEvent>) -> laravel::Result<NoContent> {
    if input.event != "page_view" {
        invalid!(event => "Select a supported event.");
    }
    if input.screen != "welcome" {
        invalid!(screen => "Select a supported screen.");
    }
    let app_config = laravel::config();
    let config = app_config.section::<Analytics>();
    let privacy_url = config.privacy_url.as_deref().and_then(|url| Url::parse(url).ok());
    if config.enabled.as_deref() != Some("true")
        || !privacy_url
            .is_some_and(|url| url.scheme() == "https" && url.username().is_empty() && url.password().is_none())
    {
        return Ok(NoContent);
    }
    if let (Some(measurement_id), Some(secret)) = (&config.ga_measurement_id, &config.ga_secret) {
        let client_id: String = session.get("analytics.client_id").unwrap_or_else(|| {
            let id = CsrfToken::new_random().secret().to_owned();
            session.put("analytics.client_id", &id);
            id
        });
        let _ = PROVIDERS.post("https://www.google-analytics.com/mp/collect")
            .query([("measurement_id", measurement_id), ("api_secret", secret)])
            .timeout(2.seconds())
            .json(json!({"client_id": client_id, "consent": {"ad_user_data": "DENIED", "ad_personalization": "DENIED"}, "events": [{"name": "page_view", "params": {"screen": "welcome"}}]}))
            .await;
    }
    if config.umami_script_url.as_deref() == Some("https://cloud.umami.is/script.js")
        && let Some(website) = &config.umami_website_id
    {
        let _ = PROVIDERS
            .post("https://gateway.umami.is/api/send")
            .header("User-Agent", "Social/1.0")
            .timeout(2.seconds())
            .json(json!({"type": "event", "payload": {"hostname": "social", "url": "/", "website": website}}))
            .await;
    }
    Ok(NoContent)
}
