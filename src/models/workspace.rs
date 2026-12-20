use laravel::db;
use laravel::model::model;
use laravel::time::Timestamp;
use nid::Nanoid;

#[model]
pub struct Workspace {
    pub id: String,
    #[serde(skip)]
    pub owner: String,
    pub name: String,
    pub timezone: String,
    pub status: String,
    #[serde(skip)]
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,
}

pub async fn provision_default(owner: &str) -> laravel::Result<()> {
    let id: Nanoid = Nanoid::new();
    let id = id.to_string();
    db::transaction(async |tx| {
        // Block concurrent workspace writes until the absence check and insert finish.
        db::query!(tx, "LOCK TABLE workspaces IN SHARE ROW EXCLUSIVE MODE")
            .statement()
            .await?;
        db::query!(
            tx,
            "INSERT INTO workspaces (id, owner, name, timezone, status, created_at, updated_at)
             SELECT {id}, {owner}, 'My workspace', 'UTC', 'active', CURRENT_TIMESTAMP, CURRENT_TIMESTAMP
             WHERE NOT EXISTS (SELECT 1 FROM workspaces WHERE owner = {owner})"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await
}
