use laravel::model::model;
use laravel::time::{Timestamp, civil::Date};

#[model]
pub struct Post {
    pub id: String,
    #[serde(skip)]
    pub workspace_id: String,
    pub body: String,
    pub planned_date: Option<Date>,
    pub status: String,
    pub revision: i64,
    #[serde(skip)]
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,
}
