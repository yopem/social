use laravel::db::seeder;

use crate::config::accounts::Accounts;
use crate::models::workspace::provision_default;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if !laravel::config().section::<Accounts>().enabled() {
        provision_default("local").await?;
    }
    Ok(())
}
