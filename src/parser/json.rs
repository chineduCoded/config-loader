use serde::de::DeserializeOwned;

use crate::{error::{ConfigError, AppResult}, parser::TypedConfigParser};

#[derive(Debug, Default)]
pub struct JsonParser;

impl TypedConfigParser for JsonParser {
    fn parse<T: DeserializeOwned>(&self, input: &str) -> AppResult<T> {
        serde_json::from_str(input)
            .map_err(
                |e| ConfigError::Json(e.to_string())
            )
    }

    fn parse_value(&self, input: &str) -> AppResult<serde_json::Value> {
        serde_json::from_str(input).map_err(|e| ConfigError::Json(e.to_string()))
    }

    fn format(&self) -> &'static str {
        "json"
    }
}
