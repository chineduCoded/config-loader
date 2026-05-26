use serde::de::DeserializeOwned;

use crate::{error::{ConfigError, AppResult}, parser::TypedConfigParser};

#[derive(Debug, Default)]
pub struct YamlParser;

impl TypedConfigParser for YamlParser {
    fn parse<T: DeserializeOwned>(&self, input: &str) -> AppResult<T> {
        serde_yaml::from_str(input)
            .map_err(
                |e| ConfigError::Yaml(e.to_string())
            )
    }

    fn parse_value(&self, input: &str) -> AppResult<serde_json::Value> {
        // serde_yaml -> serde_json::Value
        let v: serde_json::Value = serde_yaml::from_str(input)
            .map_err(|e| ConfigError::Yaml(e.to_string()))?;
        Ok(v)
    }

    fn format(&self) -> &'static str {
        "yaml"
    }
}
