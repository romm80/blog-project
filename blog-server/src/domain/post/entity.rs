use crate::domain::{
    error::DomainError,
    ids::{PostId, UserId},
    post::{content::Content, title::Title},
    post::{NewPost, UpdatePost},
};
use chrono::{DateTime, Utc};

#[derive(PartialEq, Debug)]
pub struct Post {
    pub id: PostId,
    pub title: Title,
    pub content: Content,
    pub author_id: UserId,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Post {
    pub fn new_post(new_post: NewPost, author_id: i64) -> Self {
        Self {
            id: PostId::default(),
            title: new_post.title,
            content: new_post.content,
            author_id: UserId(author_id),
            created_at: DateTime::default(),
            updated_at: DateTime::default(),
        }
    }

    pub fn update_post(self, user_id: i64, update_post: UpdatePost) -> Result<Self, DomainError> {
        if !self.is_authored_by(user_id) {
            return Err(DomainError::Forbidden(
                "only author of the post can update".to_string(),
            ));
        };

        Ok(Self {
            id: self.id,
            title: update_post.title.unwrap_or(self.title),
            content: update_post.content.unwrap_or(self.content),
            author_id: self.author_id,
            created_at: self.created_at,
            updated_at: Utc::now(),
        })
    }

    pub fn delete_post(self, user_id: i64) -> Result<PostId, DomainError> {
        if !self.is_authored_by(user_id) {
            return Err(DomainError::Forbidden(
                "only author of the post can delete".to_string(),
            ));
        };
        Ok(self.id)
    }

    pub fn is_authored_by(&self, user_id: i64) -> bool {
        self.author_id.0 == user_id
    }
}
