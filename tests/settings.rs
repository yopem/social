use laravel::testing::prelude::*;

fn auth_off() -> Application {
    app::testing::configure().with_env("AUTH_MODE", "off").create()
}

fn auth_on() -> Application {
    app::testing::configure()
        .with_envs([
            ("AUTH_MODE", "true"),
            ("APP_URL", "http://localhost:8011"),
            ("TINYAUTH_OIDC_CLIENTS_SOCIAL_CLIENTID", "social-test"),
            ("TINYAUTH_OIDC_CLIENTS_SOCIAL_CLIENTSECRET", "test-secret"),
            ("TINYAUTH_OIDC_REDIRECTURI", "http://localhost:8011/auth/callback"),
        ])
        .create()
}

#[laravel::test(app = auth_off)]
async fn settings_are_available_without_sign_in_in_local_mode(app: Application) {
    app.get("/settings")
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_header("x-robots-tag", "noindex")
        .assert_inertia()
        .component("settings");
}

#[laravel::test(app = auth_on)]
async fn settings_require_sign_in_when_auth_is_enabled(app: Application) {
    app.get("/settings").await.assert_redirect_to("/auth/login");
    app.get("/settings")
        .with_session(json!({"yopem_subject": "owner"}))
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia()
        .component("settings");
}
