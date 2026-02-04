use crate::domain::{
    error::DomainError,
    ids::PostId,
    post::{Content, Title},
};

pub struct UpdatePost {
    pub id: PostId,
    pub title: Option<Title>,
    pub content: Option<Content>,
}

impl UpdatePost {
    pub fn new(
        id: i64,
        title: Option<String>,
        content: Option<String>,
    ) -> Result<Self, DomainError> {
        match (title, content) {
            (None, None) => Err(DomainError::Validation("nothing to update".to_string())),
            (title, content) => Ok(Self {
                id: PostId(id),
                title: match title {
                    None => None,
                    Some(t) => Title::new(t.as_str())?.into(),
                },
                content: match content {
                    None => None,
                    Some(c) => Content::new(c.as_str())?.into(),
                },
            }),
        }
    }
}
