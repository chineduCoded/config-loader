use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct ServerConfig {
    #[validate(length(min = 1))]
    pub host: String,

    #[validate(range(min = 1u16, max = 65535u16))]
    pub port: u16,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct DatabaseConfig {
    #[validate(url)]
    pub url: String,

    pub pool_size: Option<u32>,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct AppConfig {
    pub env: String,

    #[validate(nested)]
    pub server: ServerConfig,

    #[validate(nested)]
    pub database: DatabaseConfig,
}
