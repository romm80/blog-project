use crate::domain::{error, post, read_model, user};

pub trait PasswordHasher: Clone + Send + 'static {
    fn hash_password(&self, password: String) -> Result<String, error::DomainError>;
    fn verify_password(&self, password: &str, hash: &str) -> Result<(), error::DomainError>;
}

pub trait TokenService: Clone + Send + 'static {
    fn generate(&self, user_id: i64, username: String) -> Result<String, error::DomainError>;
}

pub trait UserRepository: Clone + Send + Sync + 'static {
    async fn create(&self, user: user::User) -> Result<user::User, error::DomainError>;

    async fn find_by_username(
        &self,
        username: &str,
    ) -> Result<Option<user::User>, error::DomainError>;

    async fn find_by_id(&self, id: i64) -> Result<Option<user::User>, error::DomainError>;
}

pub trait PostRepository: Clone + Send + 'static {
    async fn create(&self, post: post::Post) -> Result<post::Post, error::DomainError>;
    async fn find_by_id(&self, id: i64) -> Result<Option<post::Post>, error::DomainError>;
    async fn update_post(&self, post: post::Post) -> Result<post::Post, error::DomainError>;
    async fn delete_post(&self, id: i64) -> Result<(), error::DomainError>;
    async fn list_posts(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<read_model::PostReadModel>, i64), error::DomainError>;
}
