use laravel::prelude::*;

use crate::config::public_url;

pub async fn robots() -> impl IntoResponse {
    format!(
        "User-agent: *\nDisallow: /api/\nSitemap: {}\n",
        public_url("/sitemap.xml")
    )
    .with_header("content-type", "text/plain; charset=utf-8")
}

pub async fn sitemap() -> impl IntoResponse {
    let homepage = public_url("/")
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n\
         <url><loc>{homepage}</loc></url>\n</urlset>\n"
    )
    .with_header("content-type", "application/xml; charset=utf-8")
}
