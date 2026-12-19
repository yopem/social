use laravel::model::model;
use laravel::time::Timestamp;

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
