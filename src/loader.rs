#![allow(unused)]
use serde::de::DeserializeOwned;

use crate::{
    builder::FileFormat,
    error::{AppResult, ConfigError},
    parser::{Parser, TypedConfigParser, json::JsonParser, toml::TomlParser, yaml::YamlParser},
    source::{ConfigSource, SourceKind},
};

pub struct ConfigLoader {
    sources: Vec<Box<dyn ConfigSource>>,
}

impl ConfigLoader {
    pub fn new(
        sources: impl Into<Vec<Box<dyn ConfigSource>>>,
    ) -> Self {
        Self { sources: sources.into() }
    }

    pub fn load<T: DeserializeOwned + validator::Validate>(&self) -> AppResult<T> {
        // Parse each source independently into serde_json::Value, then deep-merge
        let mut accumulator = serde_json::Value::Object(serde_json::Map::new());
        
        for source in &self.sources {
            let raw = source.load()?;
            if raw.trim().is_empty() {
                // skip empty sources (e.g., no env vars matched)
                debug_print_source_empty(source.name());
                continue; 
            }

            // debug_print_source(source.name(), &raw);

            let parsed = match source.kind() {
                SourceKind::Env => {
                    serde_json::from_str::<serde_json::Value>(&raw)
                        .map_err(|e| ConfigError::Deserialize(e.to_string()))?
                }

                SourceKind::File(format) => {
                    match format {
                        FileFormat::Toml => {
                            TomlParser::default().parse_value(&raw)?
                        }
                        FileFormat::Json => {
                            JsonParser::default().parse_value(&raw)?
                        }
                        FileFormat::Yaml => {
                            YamlParser::default().parse_value(&raw)?
                        }
                    }
                }
            };

            deep_merge(&mut accumulator, parsed);
        }
        
        let config: T = serde_json::from_value(accumulator)
            .map_err(|e| ConfigError::Deserialize(e.to_string()))?;

        config.validate()?;
        Ok(config)
    }
}

fn debug_print_source(name: &str, raw: &str) {
    if cfg!(debug_assertions) {
        eprintln!("Config source '{}':\n{}", name, raw)
    }
}

fn debug_print_source_empty(name: &str) {
    if cfg!(debug_assertions) {
        eprintln!("Config source '{}' is empty - skipping", name);
    }
}

/// Deep-merge src into dest. For objects, merge key recursively; for other types, src overrides dest
fn deep_merge(
    dest: &mut serde_json::Value,
    src: serde_json::Value
) {
    match (dest, src) {
        (serde_json::Value::Object(dest_map), serde_json::Value::Object(src_map)) => {
            for (k, v) in src_map {
                match dest_map.get_mut(&k) {
                    Some(existing) => deep_merge(existing, v),
                    None => { dest_map.insert(k, v); }
                }
            }
        }
        (dest_slot, src_val) => {
            *dest_slot = src_val;
        }
    }
}
