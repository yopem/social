use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct PostingSlot {
    pub id: String,
    #[serde(skip)]
    pub workspace_id: String,
    pub weekday: i64,
    pub time: String,
    pub status: String,
    #[serde(skip)]
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,
}
