use laravel::testing::prelude::*;

fn auth_off() -> Application {
    app::testing::configure().with_env("AUTH_MODE", "off").create()
}

fn auth_on() -> Application {
    app::testing::configure()
        .with_envs([
            ("AUTH_MODE", "true"),
            ("APP_URL", "http://localhost:8011"),
            ("OIDC_CLIENTS_CLIENT_ID", "social-test"),
            ("OIDC_CLIENTS_CLIENT_SECRET", "test-secret"),
            ("OIDC_REDIRECT_URI", "http://localhost:8011/auth/callback"),
        ])
        .create()
}

#[laravel::test(app = auth_off)]
async fn disabled_auth_hides_sign_in_and_account(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("signInEnabled", false);
    app.get("/account").await.assert_not_found();
    app.get("/auth/login").await.assert_not_found();
    app.post("/auth/logout").await.assert_not_found();
}

#[laravel::test(app = auth_on)]
async fn enabled_auth_shows_sign_in_and_redirects_guests(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("signInEnabled", true);
    app.get("/account").await.assert_redirect_to("/auth/login");
}

#[laravel::test(app = auth_on)]
async fn automatic_accounts_check_returns_once_then_retries(app: Application) {
    let start = app
        .get("/?source=test")
        .header("sec-fetch-mode", "navigate")
        .header("sec-fetch-dest", "empty")
        .await;
    start
        .assert_status(303)
        .assert_redirect_contains("prompt=none")
        .assert_session_has("yopem_login.automatic_return", "/?source=test");
    let url = openidconnect::url::Url::parse(start.headers()["location"].to_str().unwrap()).unwrap();
    let state = url
        .query_pairs()
        .find(|(key, _)| key == "state")
        .unwrap()
        .1
        .into_owned();
    let callback = app
        .get(format!("/auth/callback?error=login_required&state={state}"))
        .with_cookies_from(&start)
        .await;
    callback
        .assert_status(303)
        .assert_redirect_to("/?source=test")
        .assert_session_missing("yopem_login");
    let guest = app
        .get("/?source=test")
        .header("sec-fetch-mode", "navigate")
        .header("sec-fetch-dest", "document")
        .with_cookies_from(&callback)
        .await;
    guest.assert_ok().assert_session_missing("yopem_guest_return");
    app.get("/?source=test")
        .header("sec-fetch-mode", "navigate")
        .header("sec-fetch-dest", "document")
        .with_cookies_from(&guest)
        .await
        .assert_status(303)
        .assert_redirect_contains("prompt=none");
}

#[laravel::test(app = auth_on)]
async fn automatic_check_ignores_background_signed_in_and_signed_out_requests(app: Application) {
    let version = app.get("/").await.assert_inertia().page().version.clone();
    app.get("/")
        .header("sec-fetch-mode", "navigate")
        .header("sec-fetch-dest", "document")
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &version)
        .await
        .assert_ok()
        .assert_session_missing("yopem_login");
    for (name, value) in [("purpose", "prefetch"), ("sec-purpose", "prefetch")] {
        app.get("/")
            .header("sec-fetch-mode", "navigate")
            .header("sec-fetch-dest", "document")
            .header(name, value)
            .await
            .assert_ok()
            .assert_session_missing("yopem_login");
    }
    app.get("/").await.assert_ok().assert_session_missing("yopem_login");
    app.get("/")
        .header("sec-fetch-mode", "navigate")
        .header("sec-fetch-dest", "document")
        .with_session(json!({"yopem_subject": "user"}))
        .await
        .assert_ok()
        .assert_session_missing("yopem_login");
    let logout = app
        .post("/auth/logout")
        .with_session(json!({"yopem_subject": "user"}))
        .await;
    logout.assert_session_has("yopem_signed_out", true);
    let guest = app
        .get("/")
        .header("sec-fetch-mode", "navigate")
        .header("sec-fetch-dest", "document")
        .with_cookies_from(&logout)
        .await;
    guest.assert_ok().assert_session_missing("yopem_login");
    app.get("/auth/login")
        .with_cookies_from(&guest)
        .await
        .assert_redirect_contains("https://accounts.yopem.com/authorize?")
        .assert_session_missing("yopem_signed_out");
    app.get("/preview/not-a-token")
        .header("sec-fetch-mode", "navigate")
        .header("sec-fetch-dest", "document")
        .await
        .assert_not_found()
        .assert_session_missing("yopem_login");
}

#[laravel::test(app = auth_off)]
async fn disabled_auth_does_not_start_automatic_check(app: Application) {
    app.get("/")
        .header("sec-fetch-mode", "navigate")
        .header("sec-fetch-dest", "document")
        .await
        .assert_ok()
        .assert_session_missing("yopem_login");
}

#[laravel::test(app = auth_on)]
async fn automatic_callback_requires_matching_state_and_only_falls_back_for_interaction(app: Application) {
    let pending = json!({"yopem_login": {"state": "automatic-state", "nonce": "nonce",
        "verifier": "verifier", "expires_at": u64::MAX, "automatic_return": "/?source=test"}});
    app.get("/auth/callback?error=login_required&state=wrong")
        .with_session(pending.clone())
        .await
        .assert_status(400)
        .assert_session_present("yopem_login");
    app.get("/auth/callback?error=access_denied&state=automatic-state")
        .with_session(pending)
        .await
        .assert_status(403)
        .assert_session_missing("yopem_guest_return");
}

#[laravel::test(app = auth_on)]
async fn sign_in_redirects_with_s256_pkce(app: Application) {
    app.get("/auth/login")
        .await
        .assert_redirect_contains("https://accounts.yopem.com/authorize?")
        .assert_redirect_contains("scope=openid+profile+email")
        .assert_redirect_contains("code_challenge_method=S256")
        .assert_redirect_contains("redirect_uri=http%3A%2F%2Flocalhost%3A8011%2Fauth%2Fcallback")
        .assert_session_present("yopem_login");
}

#[laravel::test(app = auth_on)]
async fn the_account_uses_verified_session_identity(app: Application) {
    app.get("/account")
        .with_session(serde_json::json!({ "yopem_subject": "test-subject" }))
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia()
        .component("account")
        .equals("account.subject", "test-subject")
        .equals("profile.name", serde_json::Value::Null)
        .equals("profile.email", serde_json::Value::Null);

    let profile = serde_json::json!({ "name": "Ayu Pratama", "email": "ayu@example.com" });
    let session = serde_json::json!({ "yopem_subject": "test-subject", "yopem_profile": profile });
    let account = app.get("/account").with_session(session.clone()).await;
    account
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia()
        .equals("profile.name", "Ayu Pratama")
        .equals("profile.email", "ayu@example.com");
    let response = app.get("/").with_session(session.clone()).await;
    response
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_dont_see("Ayu Pratama")
        .assert_dont_see("ayu@example.com")
        .assert_dont_see("test-subject");
    let version = response.assert_inertia().page().version.clone();
    app.get("/")
        .header("X-Inertia", "true")
        .header("X-Inertia-Version", &version)
        .with_session(session.clone())
        .await
        .assert_ok()
        .assert_dont_see("Ayu Pratama")
        .assert_dont_see("ayu@example.com")
        .assert_dont_see("test-subject");
    let welcome = response.assert_inertia();
    welcome
        .equals("menuSignedIn", true)
        .missing("profile")
        .missing("menuIdentity");
    let menu = welcome.load_deferred_props().await;
    menu.equals("menuIdentity.name", "Ayu Pratama")
        .equals("menuIdentity.email", "ayu@example.com")
        .missing("menuIdentity.subject");

    let logout = app.post("/auth/logout").with_cookies_from(&account).await;
    logout
        .assert_status(303)
        .assert_redirect_to("/signed-out")
        .assert_session_missing("yopem_subject")
        .assert_session_missing("yopem_profile");
    app.get("/")
        .with_cookies_from(&account)
        .await
        .assert_ok()
        .assert_dont_see("Ayu Pratama")
        .assert_dont_see("ayu@example.com")
        .assert_dont_see("test-subject")
        .assert_inertia()
        .equals("menuSignedIn", false)
        .missing("menuIdentity");
    app.get("/account")
        .with_cookies_from(&account)
        .await
        .assert_redirect_to("/auth/login");
}

#[laravel::test(app = auth_on)]
async fn cross_site_logout_does_not_clear_the_account_session(app: Application) {
    app.post("/auth/logout")
        .header("sec-fetch-site", "cross-site")
        .with_session(json!({ "yopem_subject": "test-subject" }))
        .await
        .assert_status(403)
        .assert_header("x-csrf-error", "token-mismatch")
        .assert_session_present("yopem_subject");
}

#[laravel::test(app = auth_on)]
async fn denied_callback_consumes_the_pending_login(app: Application) {
    app.get("/auth/callback?error=access_denied&state=test-state")
        .with_session(json!({ "yopem_login": {
            "state": "test-state",
            "nonce": "test-nonce",
            "verifier": "test-verifier",
            "expires_at": u64::MAX,
        } }))
        .await
        .assert_status(403)
        .assert_see("Sign in failed")
        .assert_see("Could not sign in with Accounts.")
        .assert_session_missing("yopem_login")
        .assert_session_missing("yopem_subject");
    app.assert_database_count("workspaces", 0).await;
}

#[laravel::test(app = auth_on)]
async fn expired_callback_does_not_authenticate(app: Application) {
    app.get("/auth/callback?code=unused&state=test-state")
        .with_session(json!({ "yopem_login": {
            "state": "test-state",
            "nonce": "test-nonce",
            "verifier": "test-verifier",
            "expires_at": 0,
        } }))
        .await
        .assert_status(400)
        .assert_session_missing("yopem_login")
        .assert_session_missing("yopem_subject");
}

fn auth_on_without_credentials() -> Application {
    app::testing::configure()
        .with_envs([
            ("AUTH_MODE", "true"),
            ("OIDC_CLIENTS_CLIENT_ID", ""),
            ("OIDC_CLIENTS_CLIENT_SECRET", ""),
        ])
        .create()
}

#[laravel::test(app = auth_on_without_credentials)]
async fn auth_routes_fail_closed_without_credentials(app: Application) {
    app.get("/account").await.assert_status(503);
    app.get("/auth/login").await.assert_status(503);
}

#[laravel::test(app = auth_on)]
async fn unsolicited_callback_does_not_authenticate(app: Application) {
    app.get("/auth/callback?code=untrusted&state=untrusted")
        .await
        .assert_status(400)
        .assert_header("cache-control", "no-store")
        .assert_header("referrer-policy", "no-referrer");
    app.get("/account").await.assert_redirect_to("/auth/login");
}

#[laravel::test(app = auth_on)]
async fn unrelated_callback_preserves_the_pending_login(app: Application) {
    app.get("/auth/callback?error=access_denied&state=other-state")
        .with_session(json!({ "yopem_login": {
            "state": "original-state",
            "nonce": "test-nonce",
            "verifier": "test-verifier",
            "expires_at": u64::MAX,
        } }))
        .await
        .assert_status(400)
        .assert_session_has("yopem_login.state", "original-state")
        .assert_session_missing("yopem_subject");
}

#[laravel::test(app = auth_on)]
async fn concurrent_callbacks_cannot_reuse_a_denied_login(app: Application) {
    let pending = json!({ "yopem_login": {
        "state": "denied-state",
        "nonce": "test-nonce",
        "verifier": "test-verifier",
        "expires_at": u64::MAX,
    } });
    for status in [403, 400] {
        app.get("/auth/callback?error=access_denied&state=denied-state")
            .with_session(pending.clone())
            .await
            .assert_status(status)
            .assert_session_missing("yopem_login")
            .assert_session_missing("yopem_subject");
    }
}

#[laravel::test(app = auth_on_without_credentials)]
async fn logout_does_not_need_provider_credentials(app: Application) {
    app.post("/auth/logout")
        .with_session(json!({ "yopem_subject": "test-subject" }))
        .await
        .assert_status(303)
        .assert_redirect_to("/signed-out")
        .assert_session_missing("yopem_subject");
}

#[test]
fn unsupported_modes_stop_startup_without_exposing_the_value() {
    for value in ["TRUE", "yes", "1", " true ", "invalid-secret-value"] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_social"))
            .env("AUTH_MODE", value)
            .arg("list")
            .output()
            .unwrap();
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("AUTH_MODE"));
        if value == "invalid-secret-value" {
            assert!(!stderr.contains(value));
            assert!(!String::from_utf8_lossy(&output.stdout).contains(value));
        }
    }
}

#[laravel::test]
fn supported_modes_and_framework_blank_aliases_keep_their_meaning() {
    use app::config::accounts::Accounts;
    use laravel::config::Env;

    for (value, enabled) in [
        ("true", true),
        ("false", false),
        ("off", false),
        ("", false),
        ("null", false),
        ("empty", false),
        ("(null)", false),
        ("(empty)", false),
        ("NULL", false),
    ] {
        let env = Env::from_iter([("AUTH_MODE", value)]);
        assert_eq!(Accounts::from_env(&env).enabled(), enabled);
        app::testing::configure().with_env("AUTH_MODE", value).create();
    }
    assert!(!Accounts::from_env(&Env::default()).enabled());
}

#[laravel::test]
fn only_oidc_sessions_override_unsafe_cookie_settings() {
    use laravel::config::session::Driver;
    use laravel_core::cookie::same_site::SameSite;

    for mode in ["true", "off", "false"] {
        let app = app::testing::configure()
            .with_envs([
                ("AUTH_MODE", mode),
                ("SESSION_DRIVER", "cookie"),
                ("SESSION_COOKIE", "custom"),
                ("SESSION_DOMAIN", "example.test"),
                ("SESSION_PATH", "/custom"),
                ("SESSION_SECURE_COOKIE", "false"),
                ("SESSION_HTTP_ONLY", "false"),
                ("SESSION_SAME_SITE", "strict"),
            ])
            .create();
        let session = &app.config().session;
        if mode == "true" {
            assert_eq!(session.driver, Driver::Database);
            assert_eq!(session.cookie, "__Host-custom_oidc");
            assert_eq!(session.path, "/");
            assert!(session.domain.is_none());
            assert_eq!(session.secure, Some(true));
            assert!(session.http_only);
            assert_eq!(session.same_site, SameSite::Lax);
        } else {
            assert_eq!(session.driver, Driver::Cookie);
            assert_eq!(session.cookie, "custom");
            assert_eq!(session.path, "/custom");
            assert_eq!(session.domain.as_deref(), Some("example.test"));
            assert_eq!(session.secure, Some(false));
            assert!(!session.http_only);
            assert_eq!(session.same_site, SameSite::Strict);
        }
    }
}
