use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct PostShare {
    pub id: String,
    #[serde(skip)]
    pub post_id: String,
    #[serde(skip)]
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,
}
