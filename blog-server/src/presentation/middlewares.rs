use crate::bootstrap::TokenService;
use axum::{
    extract::{Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};

#[derive(Clone)]
pub struct AuthUser {
    pub user_id: i64,
}

/// Axum middleware для JWT-авторизации.
/// Извлекает токен из заголовка "Authorization: Bearer <token>",
/// верифицирует подпись через TokenService и, если токен валиден,
/// помещает AuthUser { user_id } в extensions запроса —
/// далее хэндлеры получают его через Extension<AuthUser>.
pub async fn authorize(
    State(state): State<TokenService>,
    header_map: HeaderMap,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = header_map
        .get(header::AUTHORIZATION)
        .ok_or(StatusCode::UNAUTHORIZED)?
        .to_str()
        .map_err(|_| StatusCode::UNAUTHORIZED)?
        .strip_prefix("Bearer ")
        .ok_or(StatusCode::UNAUTHORIZED)?
        .to_string();

    let user_id = state.verify(&token).map_err(|_| StatusCode::UNAUTHORIZED)?;
    request.extensions_mut().insert(AuthUser { user_id });

    Ok(next.run(request).await)
}
