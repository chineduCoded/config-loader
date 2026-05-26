use serde::de::DeserializeOwned;

use crate::{error::{ConfigError, AppResult}, parser::TypedConfigParser};

#[derive(Debug, Default)]
pub struct TomlParser;

impl TypedConfigParser for TomlParser {
    fn parse<T: DeserializeOwned>(&self, input: &str) -> AppResult<T> {
       toml::from_str(input)
            .map_err(
                |e| ConfigError::Toml(e.to_string())
            )
    }

    fn parse_value(&self, input: &str) -> AppResult<serde_json::Value> {
        // Parse toml::Value then convert to json Value for merging
        let tv: toml::Value = toml::from_str(input).map_err(|e| ConfigError::Toml(e.to_string()))?;
        let json = toml_to_json(tv);
        Ok(json)
    }

    fn format(&self) -> &'static str {
        "toml"
    }
}

// helper: convert toml::Value -> serde_json::Value
fn toml_to_json(tv: toml::Value) -> serde_json::Value {
    match tv {
        toml::Value::String(s) => serde_json::Value::String(s),
        toml::Value::Integer(i) => serde_json::Value::Number(serde_json::Number::from(i)),
        toml::Value::Float(f) => {
            serde_json::Number::from_f64(f).map_or(serde_json::Value::Null, serde_json::Value::Number)
        }
        toml::Value::Boolean(b) => serde_json::Value::Bool(b),
        toml::Value::Datetime(dt) => serde_json::Value::String(dt.to_string()),
        toml::Value::Array(arr) => {
            serde_json::Value::Array(arr.into_iter().map(toml_to_json).collect())
        }
        toml::Value::Table(table) => {
            let map = table.into_iter().map(|(k, v)| (k, toml_to_json(v))).collect();
            serde_json::Value::Object(map)
        }
    }
}
