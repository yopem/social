use laravel::inertia::{self, Page, props};

use crate::config::{accounts::Accounts, public_url};

pub async fn show() -> Page {
    inertia::render(
        "welcome",
        props! {
            laravelVersion => laravel::VERSION,
            canonicalUrl => public_url("/"),
            socialImageUrl => public_url("/og.png"),
            signInEnabled => laravel::config().section::<Accounts>().enabled(),
        },
    )
    .with_header("cache-control", "no-store")
}
