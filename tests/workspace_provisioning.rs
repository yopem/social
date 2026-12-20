use app::models::workspace::{Workspace, provision_default};
use laravel::model::create;
use laravel::testing::prelude::*;

fn auth_off() -> Application {
    app::testing::configure().with_env("AUTH_MODE", "off").create()
}

fn auth_on() -> Application {
    app::testing::configure().with_env("AUTH_MODE", "true").create()
}

#[laravel::test(app = auth_off)]
async fn local_seed_creates_a_default_workspace(app: Application) {
    app.seed(app::seeders::database).await;
    app.assert_database_count("workspaces", 1).await;
    app.assert_database_has(
        "workspaces",
        json!({
            "owner": "local", "name": "My workspace", "timezone": "UTC", "status": "active"
        }),
    )
    .await;
}

#[laravel::test(app = auth_on)]
async fn authenticated_seed_does_not_create_a_local_workspace(app: Application) {
    app.seed(app::seeders::database).await;
    app.assert_database_count("workspaces", 0).await;
}

#[laravel::test]
async fn provisioning_is_idempotent_and_scoped_to_the_owner(app: Application) -> laravel::Result<()> {
    provision_default("user:first").await?;
    provision_default("user:first").await?;
    provision_default("user:second").await?;
    app.assert_database_count("workspaces", 2).await;
    app.assert_database_has("workspaces", json!({ "owner": "user:first" }))
        .await;
    app.assert_database_has("workspaces", json!({ "owner": "user:second" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn existing_workspaces_including_trash_prevent_provisioning(app: Application) -> laravel::Result<()> {
    for (owner, status) in [("user:active", "active"), ("user:trash", "in_trash")] {
        create!(Workspace {
            id: owner,
            owner,
            name: "Existing",
            timezone: "UTC",
            status,
        })
        .await?;
        provision_default(owner).await?;
    }
    app.assert_database_count("workspaces", 2).await;
    app.assert_database_has(
        "workspaces",
        json!({ "owner": "user:trash", "name": "Existing", "status": "in_trash" }),
    )
    .await;
    Ok(())
}
