pub mod json;
pub mod toml;
pub mod yaml;

use serde::de::DeserializeOwned;

use crate::{
    error::AppResult, 
    parser::{
        json::JsonParser, 
        toml::TomlParser, 
        yaml::YamlParser
    }
};

#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
pub enum Parser {
    Toml,
    Json,
    Yaml,
}

impl Parser {
    pub fn into_dyn(self) -> Box<dyn ConfigParser> {
        match self {
            Parser::Toml => Box::new(TomlParser),
            Parser::Json => Box::new(JsonParser),
            Parser::Yaml => Box::new(YamlParser),
        }
    }
}

/// Object-safe parser trait (for `dyn ConfigParser`)
pub trait ConfigParser: Send + Sync {
    fn parse_dyn(&self, input: &str) -> AppResult<serde_json::Value>;
    fn format(&self) -> &'static str;
}

// Blanket implementation for all types that implement the generic version
impl<P> ConfigParser for P
where
    P: TypedConfigParser,
{
    fn parse_dyn(&self, input: &str) -> AppResult<serde_json::Value> {
        let value = <P as TypedConfigParser>::parse(self, input)?;
        Ok(value)
    }

    fn format(&self) -> &'static str {
        <P as TypedConfigParser>::format(self)
    }
}

/// This is the trait parser implementations provide
/// Keep it generic (not objec-safe) and call impls via Parser match
pub trait TypedConfigParser: Send + Sync {
    fn parse<T: DeserializeOwned>(&self, input: &str) -> AppResult<T>;
    fn parse_value(&self, input: &str) -> AppResult<serde_json::Value> {
        // Default implementation: parse to serde_json::Value by deserializing into value
        // implementations may override for more efficient conversion.
        let v = self.parse::<serde_json::Value>(input)?;
        Ok(v)
    }
    fn format(&self) -> &'static str;
}
