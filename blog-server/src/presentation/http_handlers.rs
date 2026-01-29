use crate::domain::{
    post::{NewPost, UpdatePost},
    user::{Login, NewUser},
};
use crate::infrastructure::config::AppConfig;
use crate::presentation::dto::{ListPostsResponse, Pagination};
use crate::{
    bootstrap::{App, TokenService},
    presentation::{
        dto,
        dto::{AuthResponse, Post, Token},
        error::AppError,
        middlewares,
        middlewares::AuthUser,
    },
};
use axum::{
    extract::{Path, Query, State}, http::{HeaderValue, Method, StatusCode}, middleware,
    routing::{delete, get, post, put},
    Extension,
    Json,
    Router,
};
use std::time::Duration;
use tower_http::cors::{Any, CorsLayer};

pub fn new_router(cfg: &AppConfig, app: App, jwt: TokenService) -> anyhow::Result<Router> {
    let public = Router::new()
        .route("/health", get(health))
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/posts/{id}", get(get_post))
        .route("/api/posts", get(list_posts));

    let protected = Router::new()
        .route("/api/posts", post(create_post))
        .route("/api/posts/{id}", put(update_post))
        .route("/api/posts/{id}", delete(delete_post))
        .route_layer(middleware::from_fn_with_state(jwt, middlewares::authorize));

    let mut cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers(Any)
        .max_age(Duration::from_secs(cfg.cors_max_age));
    for v in cfg.cors_origins() {
        cors = cors.allow_origin(v.parse::<HeaderValue>()?);
    }

    Ok(public.merge(protected).layer(cors).with_state(app))
}

async fn health() -> &'static str {
    "It's alive!"
}

async fn register(
    state: State<App>,
    req: Json<dto::RegisterRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    let (token, user) = state
        .auth_service
        .register(NewUser::new(&req.username, &req.email, &req.password)?)
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(AuthResponse {
            token: Token { token },
            user: user.into(),
        }),
    ))
}

async fn login(
    state: State<App>,
    req: Json<dto::LoginRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    let (token, user) = state
        .auth_service
        .login(Login::new(&req.username, &req.password)?)
        .await?;

    Ok((
        StatusCode::OK,
        Json(AuthResponse {
            token: Token { token },
            user: user.into(),
        }),
    ))
}

async fn create_post(
    state: State<App>,
    Extension(auth_user): Extension<AuthUser>,
    req: Json<dto::CreatePost>,
) -> Result<(StatusCode, Json<Post>), AppError> {
    let post = state
        .blog_service
        .create_post(auth_user.user_id, NewPost::new(&req.title, &req.content)?)
        .await?;

    Ok((StatusCode::CREATED, Json(post.into())))
}

async fn get_post(
    Path(id): Path<i64>,
    state: State<App>,
) -> Result<(StatusCode, Json<Post>), AppError> {
    let post = state.blog_service.get_post(id).await?;
    Ok((StatusCode::OK, Json(Post::from(post))))
}

async fn update_post(
    Path(id): Path<i64>,
    state: State<App>,
    Extension(auth_user): Extension<AuthUser>,
    req: Json<dto::UpdatePost>,
) -> Result<(StatusCode, Json<Post>), AppError> {
    let post = state
        .blog_service
        .update_post(
            auth_user.user_id,
            UpdatePost::new(id, req.title.as_ref(), req.content.as_ref())?,
        )
        .await?;
    Ok((StatusCode::OK, Json(Post::from(post))))
}

async fn delete_post(
    Path(id): Path<i64>,
    state: State<App>,
    Extension(auth_user): Extension<AuthUser>,
) -> Result<StatusCode, AppError> {
    state
        .blog_service
        .delete_post(auth_user.user_id, id)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_posts(
    state: State<App>,
    Query(pagination): Query<Pagination>,
) -> Result<(StatusCode, Json<ListPostsResponse>), AppError> {
    let (posts, total) = state
        .blog_service
        .get_all_posts(pagination.limit, pagination.offset)
        .await?;
    Ok((
        StatusCode::OK,
        Json(ListPostsResponse {
            posts: posts.into_iter().map(Post::from).collect(),
            total,
            limit: pagination.limit,
            offset: pagination.offset,
        }),
    ))
}
