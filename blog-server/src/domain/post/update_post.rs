use crate::domain::{
    error::DomainError,
    ids::PostId,
    post::{Content, Title},
};

pub struct UpdatePost {
    pub id: PostId,
    pub title: Title,
    pub content: Content,
}

impl UpdatePost {
    pub fn new(id: i64, title: &str, content: &str) -> Result<Self, DomainError> {
        Ok(Self {
            id: PostId(id),
            title: Title::new(title)?,
            content: Content::new(content)?,
        })
    }
}
