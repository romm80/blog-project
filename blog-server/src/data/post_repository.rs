use crate::application::ports::PostRepository;
use crate::data::map_db_error;
use crate::domain::{
    error::DomainError,
    post::{Content, Post, Title},
};
use sqlx::{
    types::chrono::{DateTime, Utc}, FromRow,
    PgPool,
};
use tracing::error;

#[derive(FromRow)]
struct PostRow {
    id: i64,
    title: String,
    content: String,
    author_id: i64,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TryFrom<PostRow> for Post {
    type Error = DomainError;
    fn try_from(post: PostRow) -> Result<Self, Self::Error> {
        Ok(Post {
            id: post.id.into(),
            title: Title::new(&post.title)?,
            content: Content::new(&post.content)?,
            author_id: post.author_id.into(),
            created_at: post.created_at,
            updated_at: post.updated_at,
        })
    }
}

#[derive(Clone)]
pub struct PostgresPostRepository {
    pool: PgPool,
}

impl PostgresPostRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    async fn get_all_posts(&self, limit: i64, offset: i64) -> Result<Vec<Post>, DomainError> {
        let post_rows: Vec<PostRow> =
            sqlx::query_as("SELECT * FROM posts ORDER BY id LIMIT $1 OFFSET $2")
                .bind(limit)
                .bind(offset)
                .fetch_all(&self.pool)
                .await
                .map_err(|e| {
                    error!(?e, "list_posts: failed to fetch posts {}", e.to_string());
                    DomainError::Internal("list_posts db error".to_string())
                })?;
        let posts: Vec<Post> = post_rows
            .into_iter()
            .map(|row| row.try_into().unwrap())
            .collect();
        Ok(posts)
    }

    async fn total_count(&self) -> Result<i64, DomainError> {
        sqlx::query_scalar("SELECT COUNT(*) AS count FROM posts")
            .fetch_one(&self.pool)
            .await
            .map_err(|e| {
                error!(?e, "total_count: failed to fetch total count posts");
                DomainError::Internal("database error".to_string())
            })
    }
}

impl PostRepository for PostgresPostRepository {
    async fn create(&self, post: Post) -> Result<Post, DomainError> {
        let row: PostRow = sqlx::query_as(
            "INSERT INTO posts (title, content, author_id) VALUES ($1, $2, $3) RETURNING *",
        )
        .bind(post.title.as_str())
        .bind(post.content.as_str())
        .bind(post.author_id.0)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| map_db_error(e, "post already exists"))?;

        row.try_into()
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<Post>, DomainError> {
        let row: Option<PostRow> = sqlx::query_as("SELECT * FROM posts WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| {
                error!("posts: find_by_id db error: {:?}", e);
                DomainError::Internal("database error".to_string())
            })?;

        let post = match row {
            None => None,
            Some(p) => Some(p.try_into()?),
        };

        Ok(post)
    }

    async fn update_post(&self, post: Post) -> Result<Post, DomainError> {
        let row: PostRow =
            sqlx::query_as("UPDATE posts SET title = $1, content = $2, updated_at = NOW() WHERE id = $3 RETURNING *")
                .bind(post.title.as_str())
                .bind(post.content.as_str())
                .bind(post.id.0)
                .fetch_one(&self.pool)
                .await
                .map_err(|e| {
                    error!("posts: update_post db error: {:?}", e);
                    DomainError::Internal("database error".to_string())
                })?;

        row.try_into()
    }

    async fn delete_post(&self, id: i64) -> Result<(), DomainError> {
        let row = sqlx::query("DELETE FROM posts WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| {
                error!("posts: delete_post db error: {:?}", e);
                DomainError::Internal("database error".to_string())
            })?;
        match row.rows_affected() {
            0 => Err(DomainError::NotFound(format!("post_id {:?} not found", id))),
            _ => Ok(()),
        }
    }

    async fn get_all_posts(
        &self,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<Post>, i64), DomainError> {
        let count = self.total_count().await?;
        let posts = self.get_all_posts(limit, offset).await?;
        Ok((posts, count))
    }
}
