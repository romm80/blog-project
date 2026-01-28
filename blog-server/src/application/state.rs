use crate::application::{
    auth_service, blog_service,
    ports::{PasswordHasher, PostRepository, TokenService, UserRepository},
};

#[derive(Clone)]
pub struct AppState<H, U, T, P>
where
    H: PasswordHasher,
    U: UserRepository,
    T: TokenService,
    P: PostRepository,
{
    pub auth_service: auth_service::AuthService<H, U, T>,
    pub blog_service: blog_service::BlogService<U, P>,
}

impl<H, U, T, P> AppState<H, U, T, P>
where
    H: PasswordHasher,
    U: UserRepository,
    T: TokenService,
    P: PostRepository,
{
    pub fn new(
        auth_service: auth_service::AuthService<H, U, T>,
        blog_service: blog_service::BlogService<U, P>,
    ) -> Self {
        Self {
            auth_service,
            blog_service,
        }
    }
}
