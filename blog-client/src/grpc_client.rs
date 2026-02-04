use crate::error::{map_grpc_error, Error};
use crate::grpc_client::blog_service_client::BlogServiceClient;
use crate::transport::{
    AuthResponseDTO, CreatePostDTO, ListPostsDTO, LoginDTO, PaginationDTO, PostDTO, RegisterDTO,
    UpdatePostDTO,
};
use tonic::metadata::{Ascii, MetadataValue};
use tonic::Request;

tonic::include_proto!("blog");

pub struct GrpcClient {
    client: BlogServiceClient<tonic::transport::Channel>,
}

impl GrpcClient {
    pub async fn new(addr: String) -> anyhow::Result<Self> {
        Ok(Self {
            client: BlogServiceClient::connect(addr).await?,
        })
    }
}

impl GrpcClient {
    pub async fn register(&mut self, req: RegisterDTO) -> Result<AuthResponseDTO, Error> {
        let resp = self
            .client
            .register_user(RegisterUserRequest {
                username: req.username,
                email: req.email,
                password: req.password,
            })
            .await;
        Ok(map_grpc_error(resp)?.into())
    }

    pub async fn login(&mut self, req: LoginDTO) -> Result<AuthResponseDTO, Error> {
        let resp = self
            .client
            .login_user(LoginUserRequest {
                username: req.username,
                password: req.password,
            })
            .await;
        Ok(map_grpc_error(resp)?.into())
    }

    pub async fn create_post(
        &mut self,
        req: CreatePostDTO,
        token: String,
    ) -> Result<PostDTO, Error> {
        let mut request = Request::new(CreatePostRequest {
            title: req.title,
            content: req.content,
        });
        Self::add_token(&mut request, token)?;

        let resp = self.client.create_post(request).await;
        let CreatePostResponse { post } = map_grpc_error(resp)?;
        Ok(post.unwrap_or(Post::default()).into())
    }

    pub async fn get_post(&mut self, id: i64) -> Result<PostDTO, Error> {
        let resp = self.client.get_post(GetPostRequest { id }).await;
        let GetPostResponse { post } = map_grpc_error(resp)?;
        Ok(post.unwrap_or_default().into())
    }

    pub async fn update_post(
        &mut self,
        id: i64,
        req: UpdatePostDTO,
        token: String,
    ) -> Result<PostDTO, Error> {
        let mut request = Request::new(UpdatePostRequest {
            id,
            title: req.title,
            content: req.content,
        });
        Self::add_token(&mut request, token)?;

        let resp = self.client.update_post(request).await;
        let UpdatePostResponse { post } = map_grpc_error(resp)?;
        Ok(post.unwrap_or(Post::default()).into())
    }

    pub async fn delete_post(&mut self, id: i64, token: String) -> Result<(), Error> {
        let mut request = Request::new(DeletePostRequest { id });
        Self::add_token(&mut request, token)?;
        let resp = self.client.delete_post(request).await;
        map_grpc_error(resp)?;
        Ok(())
    }

    pub async fn list_posts(&mut self, params: PaginationDTO) -> Result<ListPostsDTO, Error> {
        let resp = self
            .client
            .list_posts(ListPostsRequest {
                limit: Some(params.limit),
                offset: Some(params.offset),
            })
            .await;
        Ok(map_grpc_error(resp)?.into())
    }

    fn add_token<T>(request: &mut Request<T>, token: String) -> Result<(), Error> {
        let token: MetadataValue<Ascii> = format!("Bearer {}", token)
            .parse()
            .map_err(|_| Error::Authentication("invalid token".to_string()))?;
        request.metadata_mut().insert("authorization", token);
        Ok(())
    }
}
