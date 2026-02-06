use crate::application::ports;
use crate::domain::{
    error::DomainError,
    post::{NewPost, Post, UpdatePost},
    read_model,
};
use tracing::info;

#[derive(Clone)]
pub struct BlogService<U, P>
where
    U: ports::UserRepository,
    P: ports::PostRepository,
{
    user_repo: U,
    post_repo: P,
}

impl<U, P> BlogService<U, P>
where
    U: ports::UserRepository,
    P: ports::PostRepository,
{
    pub fn new(user_repo: U, post_repo: P) -> Self {
        Self {
            user_repo,
            post_repo,
        }
    }

    pub async fn create_post(&self, user_id: i64, new_post: NewPost) -> Result<Post, DomainError> {
        if self.user_repo.find_by_id(user_id).await?.is_none() {
            return Err(DomainError::NotFound(format!("user_id {}", user_id)));
        }

        let post = self
            .post_repo
            .create(Post::new_post(new_post, user_id))
            .await?;
        info!(post_id = ?post.id, "created post");
        Ok(post)
    }

    pub async fn get_post(&self, id: i64) -> Result<Post, DomainError> {
        match self.post_repo.find_by_id(id).await? {
            None => Err(DomainError::NotFound(format!("post_id {:?} not found", id))),
            Some(post) => Ok(post),
        }
    }

    pub async fn list_posts(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<read_model::PostReadModel>, i64), DomainError> {
        self.post_repo.list_posts(limit, offset).await
    }

    pub async fn update_post(
        &self,
        user_id: i64,
        update_post: UpdatePost,
    ) -> Result<Post, DomainError> {
        if self.user_repo.find_by_id(user_id).await?.is_none() {
            return Err(DomainError::NotFound(format!("user_id {}", user_id)));
        }

        match self.post_repo.find_by_id(update_post.id.into()).await? {
            None => Err(DomainError::NotFound(format!(
                "post {:?} not found",
                update_post.id
            ))),
            Some(post) => {
                let updated = post.update_post(user_id, update_post)?;
                info!(post_id = ?updated.id, "updated post");
                self.post_repo.update_post(updated).await
            }
        }
    }

    pub async fn delete_post(&self, user_id: i64, post_id: i64) -> Result<(), DomainError> {
        if self.user_repo.find_by_id(user_id).await?.is_none() {
            return Err(DomainError::NotFound(format!("user_id {}", user_id)));
        }

        match self.post_repo.find_by_id(post_id).await? {
            None => Err(DomainError::NotFound(format!(
                "post_id {:?} not found",
                post_id
            ))),
            Some(post) => {
                let id = post.delete_post(user_id)?;
                self.post_repo.delete_post(id.0).await?;
                info!(post_id = ?id, "deleted post");
                Ok(())
            }
        }
    }
}
