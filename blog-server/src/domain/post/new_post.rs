use crate::domain::error::DomainError;
use crate::domain::post::{Content, Title};

pub struct NewPost {
    pub title: Title,
    pub content: Content,
}

impl NewPost {
    pub fn new(title: &str, content: &str) -> Result<Self, DomainError> {
        Ok(Self {
            title: Title::new(title)?,
            content: Content::new(content)?,
        })
    }
}
