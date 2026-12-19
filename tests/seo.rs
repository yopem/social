use laravel::testing::prelude::*;

#[laravel::test]
async fn invalid_preview_links_are_private(app: Application) {
    app.get("/preview/missing")
        .await
        .assert_not_found()
        .assert_header("referrer-policy", "no-referrer")
        .assert_header("cache-control", "no-store")
        .assert_header("x-robots-tag", "noindex, nofollow");
}

#[laravel::test]
async fn signed_out_page_is_not_indexed(app: Application) {
    app.get("/signed-out")
        .await
        .assert_ok()
        .assert_see(r#"name="robots" content="noindex, nofollow""#)
        .assert_see("Signed out");
}

#[laravel::test]
async fn the_site_lists_public_pages_for_search_engines(app: Application) {
    app.get("/robots.txt").await.assert_ok().assert_see("/sitemap.xml");

    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/xml; charset=utf-8")
        .assert_see("<urlset")
        .assert_dont_see("/offline.html")
        .assert_dont_see("/api/");
}

#[laravel::test]
async fn offline_page_has_no_session_or_index_entry(app: Application) {
    app.get("/offline.html")
        .await
        .assert_ok()
        .assert_header_missing("set-cookie")
        .assert_see(r#"name="robots" content="noindex, nofollow""#)
        .assert_see("You are offline");
}

#[laravel::test]
async fn missing_pages_keep_the_http_status_and_response_format(app: Application) {
    let response = app.get("/not-a-page").await;
    response.assert_not_found();
    let page = response.assert_inertia();
    assert_eq!(page.page().component, "error");
    assert_eq!(page.page().props["error"]["status"], 404);

    app.post("/not-a-page").await.assert_not_found();

    app.get("/not-a-page")
        .header("Accept", "application/json")
        .await
        .assert_not_found()
        .assert_header("content-type", "application/json");
}
