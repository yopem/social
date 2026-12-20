use laravel::testing::prelude::*;

fn authenticated() -> Application {
    app::testing::configure().with_env("AUTH_MODE", "true").create()
}

fn unavailable_database() -> Application {
    database_at("postgres://readiness:private-secret@127.0.0.1:1/readiness")
}

fn database_at(url: &str) -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("AUTH_MODE", "true"),
            ("SESSION_DRIVER", "database"),
            ("DATABASE_URL", url),
        ])
        .create()
}

#[laravel::test(app = authenticated)]
async fn readiness_and_liveness_allow_guests_when_database_is_available(app: Application) {
    app.get("/ready")
        .await
        .assert_ok()
        .assert_header_missing("location")
        .assert_header_missing("set-cookie");
    app.get("/health")
        .await
        .assert_ok()
        .assert_header_missing("location")
        .assert_header_missing("set-cookie");
    app.get("/up").await.assert_ok().assert_header_missing("location");
}

#[laravel::test(app = unavailable_database)]
async fn readiness_fails_safely_without_database_and_liveness_stays_up(app: Application) {
    let response = tokio::time::timeout(std::time::Duration::from_secs(3), app.get("/ready"))
        .await
        .expect("readiness must be bounded");
    response
        .assert_status(503)
        .assert_header_missing("location")
        .assert_header_missing("set-cookie")
        .assert_dont_see("private-secret")
        .assert_dont_see("127.0.0.1");
    app.get("/health")
        .await
        .assert_ok()
        .assert_header_missing("location")
        .assert_header_missing("set-cookie");
    app.get("/up").await.assert_ok().assert_header_missing("location");
}

#[tokio::test]
async fn readiness_times_out_when_database_does_not_respond() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (_connection, _) = listener.accept().unwrap();
        std::thread::sleep(std::time::Duration::from_secs(4));
    });
    let app = database_at(&format!("postgres://readiness:secret@{address}/readiness"));
    let response = tokio::time::timeout(std::time::Duration::from_secs(3), app.get("/ready"))
        .await
        .expect("readiness must time out");
    response.assert_status(503).assert_header_missing("location");
    server.join().unwrap();
}
