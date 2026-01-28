use serde::Deserialize;

#[derive(Deserialize)]
pub struct AppConfig {
    pub http_host: String,
    pub http_port: u16,
    pub grpc_host: String,
    pub grpc_port: u16,
    cors_origins: String,
    pub cors_max_age: u64,

    pub db_host: String,
    pub db_port: u16,
    pub db_name: String,
    pub db_user: String,
    pub db_password: String,
    pub db_max_conn: u32,
    pub db_min_conn: u32,
    pub db_timeout: u64,

    pub jwt_secret: String,
    pub jwt_expiration_hours: u64,
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self, envy::Error> {
        envy::from_env::<Self>()
    }

    pub fn db_url(&self) -> String {
        format!(
            "postgres://{}:{}@{}:{}/{}",
            self.db_user, self.db_password, self.db_host, self.db_port, self.db_name
        )
    }

    pub fn cors_origins(&self) -> Vec<String> {
        self.cors_origins
            .split(',')
            .map(|s| s.trim().to_string())
            .collect()
    }
}
