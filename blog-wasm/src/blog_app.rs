use gloo_storage::{LocalStorage, Storage};

const BLOG_TOKEN_STORAGE_KEY: &str = "blog_token";

#[derive(Clone, Default)]
pub struct BlogApp {
    server_url: String,
    token: String,
    user_id: i64,
    username: String,
}

impl BlogApp {
    pub fn new(server_url: String) -> Self {
        let token: String = LocalStorage::get(BLOG_TOKEN_STORAGE_KEY).unwrap_or_default();
        let user = extract_user_from_token(&token).unwrap_or_default();
        Self {
            server_url,
            token,
            user_id: user.0,
            username: user.1,
        }
    }

    pub fn get_server_url(&self) -> &str {
        self.server_url.as_str()
    }

    pub fn set_token(&mut self, token: String) {
        let _ = LocalStorage::set(BLOG_TOKEN_STORAGE_KEY, &token);
        let user = extract_user_from_token(&token).unwrap_or_default();
        self.user_id = user.0;
        self.username = user.1;
        self.token = token;
    }

    pub fn get_token(&self) -> &str {
        self.token.as_str()
    }

    pub fn clear_token(&mut self) {
        LocalStorage::delete(BLOG_TOKEN_STORAGE_KEY);
        self.token = String::new();
    }

    pub fn is_authenticated(&self) -> bool {
        !self.token.is_empty()
    }

    pub fn is_author(&self, id: i64) -> bool {
        self.user_id == id
    }

    pub fn get_username(&self) -> String {
        self.username.clone()
    }
}

/// Извлекает user_id и username из JWT-токена без проверки подписи.
/// JWT состоит из трёх частей (header.payload.signature), разделённых точкой.
/// Декодируем только payload (parts[1]) из Base64, парсим как JSON
/// и читаем claims "sub" (user_id) и "username".
/// Верификация подписи не нужна — токен уже проверен сервером при выдаче,
/// здесь мы только извлекаем данные для отображения в UI.
fn extract_user_from_token(token: &str) -> Option<(i64, String)> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return None;
    }

    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    let payload = URL_SAFE_NO_PAD.decode(parts[1]).ok()?;
    let claims: serde_json::Value = serde_json::from_slice(&payload).ok()?;

    let user_id = claims.get("sub")?.as_i64()?;
    let username = claims.get("username")?.as_str()?.to_string();

    Some((user_id, username))
}
