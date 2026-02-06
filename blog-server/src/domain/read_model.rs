use chrono::{DateTime, Utc};

#[derive(PartialEq, Debug)]
pub struct PostReadModel {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub author_id: i64,
    pub author: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
