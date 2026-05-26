use thiserror::Error;
use validator::ValidationErrors;

#[non_exhaustive]
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("TOML parse error: {0}")]
    Toml(String),

    #[error("JSON parse error: {0}")]
    Json(String),

    #[error("YAML parse error: {0}")]
    Yaml(String),

    #[error("deserialize error: {0}")]
    Deserialize(String),

    #[error("validation error: {0}")]
    Validation(String),

    #[error("missing required field: {0}")]
    MissingField(String),

    #[error("configuration source error: {0}")]
    Source(String),
}

impl From<ValidationErrors> for ConfigError {
    fn from(err: ValidationErrors) -> Self {
        ConfigError::Validation(err.to_string())
    }
}

pub type AppResult<T> = Result<T, ConfigError>;
