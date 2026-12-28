use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::OnceLock;
use std::time::{Duration, SystemTime};

use super::ISSUER;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use openidconnect::core::{CoreIdToken, CoreIdTokenClaims, CoreJwsSigningAlgorithm, CoreRsaPrivateSigningKey};
use openidconnect::url::{Url, form_urlencoded};
use openidconnect::{
    Audience, EmptyAdditionalClaims, EndUserEmail, IssuerUrl, JsonWebKeyId, Nonce, PkceCodeChallenge, PkceCodeVerifier,
    PrivateSigningKey, StandardClaims, SubjectIdentifier,
};

const CALLBACK: &str = "https://social.test/auth/callback";
const CLIENT_ID: &str = "social-test";
const CLIENT_SECRET: &str = "oidc-test";

static SERVER: OnceLock<std::net::SocketAddr> = OnceLock::new();

// Keep the issuer and endpoint checks. Send only the transport to the local fixture.
pub(super) fn loopback(mut request: openidconnect::HttpRequest) -> std::io::Result<openidconnect::HttpRequest> {
    let server = SERVER.get().ok_or_else(|| std::io::Error::other("No local issuer"))?;
    *request.uri_mut() = format!("http://{server}{}", request.uri().path()).parse().unwrap();
    Ok(request)
}

fn application() -> Application {
    crate::testing::configure()
        .with_envs([
            ("APP_URL", "https://social.test"),
            ("AUTH_MODE", "true"),
            ("OIDC_CLIENTS_CLIENT_ID", CLIENT_ID),
            ("OIDC_CLIENTS_CLIENT_SECRET", CLIENT_SECRET),
            ("OIDC_REDIRECT_URI", CALLBACK),
        ])
        .create()
}

#[laravel::test(app = application)]
async fn local_oidc_login(app: Application) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    SERVER.set(listener.local_addr().unwrap()).unwrap();
    let start = app
        .get("/?source=automatic")
        .header("sec-fetch-mode", "navigate")
        .header("sec-fetch-dest", "document")
        .await;
    let params = authorization(&start);
    let callback = format!("/auth/callback?code=valid&state={}", params["state"]);
    let token_request = reqwest::Client::new()
        .post(format!("{ISSUER}/api/oidc/token"))
        .basic_auth(CLIENT_ID, Some(CLIENT_SECRET))
        .build()
        .unwrap();
    let expected_authorization = token_request.headers()[reqwest::header::AUTHORIZATION]
        .to_str()
        .unwrap()
        .to_owned();
    let server = std::thread::spawn(move || {
        for stream in listener.incoming().take(3) {
            serve(stream.unwrap(), ISSUER, &params, &expected_authorization);
        }
    });
    let signed_in = app.get(&callback).with_cookies_from(&start).await;
    signed_in
        .assert_redirect_to("/?source=automatic")
        .assert_session_missing("yopem_login")
        .assert_session_has("yopem_subject", "verified-subject")
        .assert_session_has("yopem_profile.email", "verified@example.test");
    server.join().unwrap();
    app.assert_database_count("workspaces", 1).await;
    app.assert_database_has(
        "workspaces",
        json!({ "owner": "user:verified-subject", "name": "My workspace", "timezone": "UTC", "status": "active" }),
    )
    .await;
    app.get("/account").with_cookies_from(&signed_in).await.assert_ok();
    app.get("/account")
        .with_cookies_from(&start)
        .await
        .assert_redirect_to("/auth/login");
    app.get(&callback).with_cookies_from(&start).await.assert_status(400);
    app.post("/auth/logout")
        .with_cookies_from(&signed_in)
        .await
        .assert_session_missing("yopem_subject");
    app.get("/account")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/auth/login");
}

fn authorization(response: &TestResponse) -> HashMap<String, String> {
    response.assert_redirect();
    let url = Url::parse(response.headers()["location"].to_str().unwrap()).unwrap();
    assert_eq!(url.origin().ascii_serialization(), ISSUER);
    assert_eq!(url.path(), "/authorize");
    let params: HashMap<_, _> = url.query_pairs().into_owned().collect();
    assert_eq!(params["response_type"], "code");
    assert_eq!(params["client_id"], CLIENT_ID);
    assert_eq!(params["redirect_uri"], CALLBACK);
    assert_eq!(params["scope"], "openid profile email");
    assert_eq!(params["code_challenge_method"], "S256");
    assert_eq!(params["prompt"], "none");
    assert_ne!(params["state"], params["nonce"]);
    params
}

fn serve(mut stream: TcpStream, issuer: &str, params: &HashMap<String, String>, expected_authorization: &str) {
    let mut request = BufReader::new(&mut stream);
    let mut line = String::new();
    request.read_line(&mut line).unwrap();
    let path = line.split_ascii_whitespace().nth(1).unwrap().to_owned();
    let mut length = 0;
    let mut confidential = false;
    loop {
        line.clear();
        request.read_line(&mut line).unwrap();
        if line.trim().is_empty() {
            break;
        }
        let (name, value) = line.trim().split_once(':').unwrap();
        if name.eq_ignore_ascii_case("content-length") {
            length = value.trim().parse::<usize>().unwrap();
        }
        if name.eq_ignore_ascii_case("authorization") {
            confidential = value.trim() == expected_authorization;
        }
    }
    let mut body = vec![0; length];
    request.read_exact(&mut body).unwrap();
    let key = CoreRsaPrivateSigningKey::from_pem(
        include_str!("fixture.pem"),
        Some(JsonWebKeyId::new("fixture".to_owned())),
    )
    .unwrap();
    let payload = match path.as_str() {
        "/.well-known/openid-configuration" => json!({
            "issuer": issuer,
            "authorization_endpoint": format!("{issuer}/authorize"),
            "token_endpoint": format!("{issuer}/api/oidc/token"),
            "jwks_uri": format!("{issuer}/.well-known/jwks.json"),
            "response_types_supported": ["code"],
            "subject_types_supported": ["pairwise"],
            "id_token_signing_alg_values_supported": ["RS256"],
            "token_endpoint_auth_methods_supported": ["client_secret_basic"],
        }),
        "/.well-known/jwks.json" => json!({ "keys": [key.as_verification_key()] }),
        "/api/oidc/token" => token(issuer, &body, confidential, &key, params),
        _ => panic!("Unexpected OIDC request path: {path}"),
    }
    .to_string();
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        payload.len()
    )
    .unwrap();
}

fn token(
    issuer: &str,
    body: &[u8],
    confidential: bool,
    key: &CoreRsaPrivateSigningKey,
    params: &HashMap<String, String>,
) -> serde_json::Value {
    let fields: HashMap<_, _> = form_urlencoded::parse(body).into_owned().collect();
    assert!(confidential);
    assert_eq!(fields["grant_type"], "authorization_code");
    assert_eq!(fields["redirect_uri"], CALLBACK);
    assert_eq!(fields["code"], "valid");
    let verifier = PkceCodeVerifier::new(fields["code_verifier"].clone());
    assert_eq!(
        PkceCodeChallenge::from_code_verifier_sha256(&verifier).as_str(),
        params["code_challenge"]
    );
    let now = SystemTime::now();
    let signed = CoreIdToken::new(
        CoreIdTokenClaims::new(
            IssuerUrl::new(issuer.to_owned()).unwrap(),
            vec![Audience::new(CLIENT_ID.to_owned())],
            (now + Duration::from_secs(300)).into(),
            now.into(),
            StandardClaims::new(SubjectIdentifier::new("verified-subject".to_owned()))
                .set_email(Some(EndUserEmail::new("verified@example.test".to_owned()))),
            EmptyAdditionalClaims {},
        )
        .set_nonce(Some(Nonce::new(params["nonce"].clone()))),
        key,
        CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256,
        None,
        None,
    )
    .unwrap()
    .to_string();
    json!({ "access_token": "fake-access-token", "token_type": "Bearer", "id_token": signed })
}
