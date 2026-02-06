use crate::grpc_client::{AuthUserResponse, ListPostsResponse, Post, PostRead, User};
use chrono::{TimeZone, Utc};
use serde::{Deserialize, Serialize};

pub enum Transport {
    Http(String),
    Grpc(String),
}

#[derive(Debug, Serialize)]
pub struct RegisterDTO {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginDTO {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct UserDTO {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub created_at: chrono::DateTime<Utc>,
}

impl From<User> for UserDTO {
    fn from(user: User) -> Self {
        let t = Utc.timestamp_opt(user.created_at, 0).single();
        if t.is_none() {
            eprintln!("wrong user.created_at timestamp: {}", user.created_at)
        }
        Self {
            id: user.id,
            username: user.username,
            email: user.email,
            created_at: t.unwrap_or_default(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct AuthResponseDTO {
    pub token: String,
    pub user: UserDTO,
}

impl From<AuthUserResponse> for AuthResponseDTO {
    fn from(response: AuthUserResponse) -> Self {
        AuthResponseDTO {
            token: response.token,
            user: response.user.unwrap_or_default().into(),
        }
    }
}

#[derive(Serialize)]
pub struct CreatePostDTO {
    pub title: String,
    pub content: String,
}

#[derive(Serialize)]
pub struct UpdatePostDTO {
    pub title: Option<String>,
    pub content: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PostDTO {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub author_id: i64,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
}

impl From<Post> for PostDTO {
    fn from(post: Post) -> Self {
        let created_at = Utc.timestamp_opt(post.created_at, 0).single();
        if created_at.is_none() {
            eprintln!("wrong post.created_at timestamp: {}", post.created_at)
        }
        let updated_at = Utc.timestamp_opt(post.updated_at, 0).single();
        if updated_at.is_none() {
            eprintln!("wrong post.updated_at timestamp: {}", post.updated_at)
        }

        Self {
            id: post.id,
            title: post.title,
            content: post.content,
            author_id: post.author_id,
            created_at: created_at.unwrap_or_default(),
            updated_at: updated_at.unwrap_or_default(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct PostReadModelDTO {
    pub id: i64,
    pub title: String,
    pub content: String,
    pub author_id: i64,
    pub author: String,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
}

impl From<PostRead> for PostReadModelDTO {
    fn from(post: PostRead) -> Self {
        let created_at = Utc.timestamp_opt(post.created_at, 0).single();
        if created_at.is_none() {
            eprintln!("wrong post.created_at timestamp: {}", post.created_at)
        }
        let updated_at = Utc.timestamp_opt(post.updated_at, 0).single();
        if updated_at.is_none() {
            eprintln!("wrong post.updated_at timestamp: {}", post.updated_at)
        }

        Self {
            id: post.id,
            title: post.title,
            content: post.content,
            author_id: post.author_id,
            author: post.author,
            created_at: created_at.unwrap_or_default(),
            updated_at: updated_at.unwrap_or_default(),
        }
    }
}

#[derive(Serialize, Debug)]
pub struct PaginationDTO {
    pub limit: i64,
    pub offset: i64,
}

#[derive(Debug, Deserialize)]
pub struct ListPostsDTO {
    pub posts: Vec<PostReadModelDTO>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

impl From<ListPostsResponse> for ListPostsDTO {
    fn from(response: ListPostsResponse) -> Self {
        Self {
            posts: response.posts.into_iter().map(|p| p.into()).collect(),
            total: response.total,
            limit: response.limit,
            offset: response.offset,
        }
    }
}
