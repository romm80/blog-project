use crate::application::blog_service;
use crate::presentation::grpc_service::GrpcService;
use crate::presentation::grpc_service::blog_service_server::BlogServiceServer;
use crate::{
    application::{auth_service, state},
    data, infrastructure,
    infrastructure::config::AppConfig,
    presentation,
};
use anyhow::Context;
use axum::Router;
use sqlx::PgPool;

pub type PasswordHasher = infrastructure::auth::Argon2Hasher;
pub type UserRepository = data::user_repository::PostgresUserRepository;
pub type TokenService = infrastructure::auth::JwtService;
pub type PostRepository = data::post_repository::PostgresPostRepository;

pub type App = state::AppState<PasswordHasher, UserRepository, TokenService, PostRepository>;

pub async fn create_app(
    cfg: &AppConfig,
) -> Result<(Router, BlogServiceServer<GrpcService>), anyhow::Error> {
    let db_pool = init_db(cfg).await?;

    let hasher = infrastructure::auth::Argon2Hasher::new();
    let token_service = infrastructure::auth::JwtService::new(cfg);

    let user_repo = data::user_repository::PostgresUserRepository::new(db_pool.clone());
    let auth_service =
        auth_service::AuthService::new(hasher, user_repo.clone(), token_service.clone());

    let post_repo = data::post_repository::PostgresPostRepository::new(db_pool);
    let blog_service = blog_service::BlogService::new(user_repo, post_repo);
    let app = state::AppState::new(auth_service, blog_service);

    let http_router =
        presentation::http_handlers::new_router(cfg, app.clone(), token_service.clone())?;
    let grpc_service = GrpcService::new(app, token_service);

    Ok((http_router, grpc_service))
}

async fn init_db(cfg: &AppConfig) -> Result<PgPool, anyhow::Error> {
    let db_pool = infrastructure::database::connect(cfg)
        .await
        .context("failed to connect to database")?;
    infrastructure::database::run_migrations(&db_pool)
        .await
        .context("migration failed")?;
    Ok(db_pool)
}
