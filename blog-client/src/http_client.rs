use crate::error::{map_http_error, Error};
use crate::transport::{
    AuthResponseDTO, CreatePostDTO, ListPostsDTO, LoginDTO, PaginationDTO, PostDTO, RegisterDTO,
    UpdatePostDTO,
};
use reqwest::header::AUTHORIZATION;
use reqwest::Response;
use serde::Deserialize;
use std::time::Duration;

pub struct HttpClient {
    addr: String,
    client: reqwest::Client,
}

impl HttpClient {
    pub fn new(addr: String) -> Self {
        let client = reqwest::Client::builder()
            .user_agent("blog-client")
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .build()
            .expect("Failed to create HTTP client");

        Self { addr, client }
    }

    pub async fn register(&self, register: RegisterDTO) -> Result<AuthResponseDTO, Error> {
        let response = self
            .client
            .post(format!("{}/api/auth/register", self.addr.as_str()))
            .json(&register)
            .send()
            .await?;

        Self::deserialize_response(response).await
    }

    pub async fn login(&self, req: LoginDTO) -> Result<AuthResponseDTO, Error> {
        let response = self
            .client
            .post(format!("{}/api/auth/login", self.addr.as_str()))
            .json(&req)
            .send()
            .await?;
        Self::deserialize_response(response).await
    }

    pub async fn create_post(&self, req: CreatePostDTO, token: String) -> Result<PostDTO, Error> {
        let response = self
            .client
            .post(format!("{}/api/posts", self.addr.as_str()))
            .json(&req)
            .header(AUTHORIZATION, format!("Bearer {}", token))
            .send()
            .await?;
        Self::deserialize_response(response).await
    }

    pub async fn get_post(&self, id: i64) -> Result<PostDTO, Error> {
        let response = self
            .client
            .get(format!("{}/api/posts/{id}", self.addr.as_str()))
            .send()
            .await?;
        Self::deserialize_response(response).await
    }

    pub async fn update_post(
        &self,
        id: i64,
        req: UpdatePostDTO,
        token: String,
    ) -> Result<PostDTO, Error> {
        let response = self
            .client
            .put(format!("{}/api/posts/{id}", self.addr.as_str()))
            .json(&req)
            .header(AUTHORIZATION, format!("Bearer {}", token))
            .send()
            .await?;
        Self::deserialize_response(response).await
    }

    pub async fn delete_post(&self, id: i64, token: String) -> Result<(), Error> {
        let response = self
            .client
            .delete(format!("{}/api/posts/{id}", self.addr.as_str()))
            .header(AUTHORIZATION, format!("Bearer {}", token))
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(map_http_error(response.status(), response.text().await?));
        }
        Ok(())
    }

    pub async fn list_posts(&self, params: PaginationDTO) -> Result<ListPostsDTO, Error> {
        let response = self
            .client
            .get(format!("{}/api/posts", self.addr.as_str()))
            .query(&params)
            .send()
            .await?;
        Self::deserialize_response(response).await
    }

    async fn deserialize_response<T>(response: Response) -> Result<T, Error>
    where
        T: for<'de> Deserialize<'de>,
    {
        if response.status().is_success() {
            Ok(response.json::<T>().await?)
        } else {
            Err(map_http_error(response.status(), response.text().await?))
        }
    }
}
