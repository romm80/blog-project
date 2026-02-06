use crate::bootstrap::{App, TokenService};
use crate::domain::{
    post::{NewPost, UpdatePost},
    read_model,
    user::{Login, NewUser},
    {post, user},
};
use crate::presentation::grpc_service::blog_service_server::{BlogService, BlogServiceServer};
use tonic::metadata::MetadataMap;
use tonic::{Request, Response, Status};

tonic::include_proto!("blog");

pub struct GrpcService {
    state: App,
    token_service: TokenService,
}

impl GrpcService {
    pub fn new(app: App, token_service: TokenService) -> BlogServiceServer<Self> {
        BlogServiceServer::new(Self {
            state: app,
            token_service,
        })
    }

    fn auth_user(&self, metadata: &MetadataMap) -> Result<i64, Status> {
        let token = metadata
            .get("authorization")
            .ok_or(Status::unauthenticated("missing authorization token"))?
            .to_str()
            .map_err(|_| Status::unauthenticated("invalid authorization token"))?
            .strip_prefix("Bearer ")
            .ok_or(Status::unauthenticated("invalid authorization token"))?
            .to_string();

        self.token_service
            .verify(&token)
            .map_err(|_| Status::unauthenticated("invalid authorization token"))
    }
}

#[tonic::async_trait]
impl BlogService for GrpcService {
    async fn register_user(
        &self,
        request: Request<RegisterUserRequest>,
    ) -> Result<Response<AuthUserResponse>, Status> {
        let req = request.into_inner();
        let (token, user) = self
            .state
            .auth_service
            .register(NewUser::new(&req.username, &req.email, &req.password)?)
            .await?;

        Ok(Response::new(AuthUserResponse {
            token,
            user: Some(user.into()),
        }))
    }

    async fn login_user(
        &self,
        request: Request<LoginUserRequest>,
    ) -> Result<Response<AuthUserResponse>, Status> {
        let req = request.into_inner();
        let (token, user) = self
            .state
            .auth_service
            .login(Login::new(&req.username, &req.password))
            .await?;

        Ok(Response::new(AuthUserResponse {
            token,
            user: Some(user.into()),
        }))
    }

    async fn create_post(
        &self,
        request: Request<CreatePostRequest>,
    ) -> Result<Response<CreatePostResponse>, Status> {
        let user_id = self.auth_user(request.metadata())?;
        let req = request.into_inner();
        let post = self
            .state
            .blog_service
            .create_post(user_id, NewPost::new(&req.title, &req.content)?)
            .await?;

        Ok(Response::new(CreatePostResponse {
            post: Some(post.into()),
        }))
    }

    async fn get_post(
        &self,
        request: Request<GetPostRequest>,
    ) -> Result<Response<GetPostResponse>, Status> {
        let req = request.into_inner();
        let post = self.state.blog_service.get_post(req.id).await?;

        Ok(Response::new(GetPostResponse {
            post: Some(post.into()),
        }))
    }

    async fn update_post(
        &self,
        request: Request<UpdatePostRequest>,
    ) -> Result<Response<UpdatePostResponse>, Status> {
        let user_id = self.auth_user(request.metadata())?;
        let req = request.into_inner();
        let post = self
            .state
            .blog_service
            .update_post(
                user_id,
                UpdatePost::new(req.id, req.title.clone(), req.content.clone())?,
            )
            .await?;

        Ok(Response::new(UpdatePostResponse {
            post: Some(post.into()),
        }))
    }

    async fn delete_post(
        &self,
        request: Request<DeletePostRequest>,
    ) -> Result<Response<()>, Status> {
        let user_id = self.auth_user(request.metadata())?;
        let req = request.into_inner();
        self.state.blog_service.delete_post(user_id, req.id).await?;

        Ok(Response::new(()))
    }

    async fn list_posts(
        &self,
        request: Request<ListPostsRequest>,
    ) -> Result<Response<ListPostsResponse>, Status> {
        let req = request.into_inner();
        let limit = req.limit.unwrap_or(10);
        let offset = req.offset.unwrap_or(0);
        let (posts, total) = self.state.blog_service.list_posts(limit, offset).await?;

        Ok(Response::new(ListPostsResponse {
            posts: posts.into_iter().map(Into::into).collect(),
            total,
            limit,
            offset,
        }))
    }
}

impl From<user::User> for User {
    fn from(user: user::User) -> Self {
        Self {
            id: user.id.into(),
            username: user.username.as_str().into(),
            email: user.email.as_str().into(),
            created_at: user.created_at.timestamp(),
        }
    }
}

impl From<post::Post> for Post {
    fn from(post: post::Post) -> Self {
        Self {
            id: post.id.into(),
            title: post.title.as_str().into(),
            content: post.content.as_str().into(),
            author_id: post.author_id.into(),
            created_at: post.created_at.timestamp(),
            updated_at: post.updated_at.timestamp(),
        }
    }
}

impl From<read_model::PostReadModel> for PostRead {
    fn from(post: read_model::PostReadModel) -> Self {
        Self {
            id: post.id,
            title: post.title,
            content: post.content,
            author_id: post.author_id,
            author: post.author,
            created_at: post.created_at.timestamp(),
            updated_at: post.updated_at.timestamp(),
        }
    }
}
