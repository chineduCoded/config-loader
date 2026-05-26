use crate::{error::{AppResult, ConfigError}, source::{ConfigSource, SourceKind}};
use serde_json::{Map, Value};

#[derive(Debug, Clone)]
pub struct EnvSource {
    prefix: String,
}

impl EnvSource {
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
        }
    }
}

impl ConfigSource for EnvSource {
    fn name(&self) -> &'static str {
        "environment"
    }

    fn kind(&self) -> SourceKind {
        SourceKind::Env
    }

    fn load(&self) -> AppResult<String> {
        let mut map = Map::new();
        let mut found = false;

        for (k, v) in std::env::vars() {
            let Some(rest) = k.strip_prefix(&self.prefix) else {
                continue;
            };

            found = true;

            let key = rest.trim_start_matches('_');
            let path: Vec<&str> = key
                .split("__")
                .filter(|s| !s.is_empty())
                .collect();

            insert_path(&mut map, &path, infer_value(&v));
        }

        if !found {
            return Ok(String::new());
        }

        serde_json::to_string(&Value::Object(map))
            .map_err(|e| ConfigError::Source(e.to_string()))
    }
}

fn insert_path(
    map: &mut Map<String, Value>,
    path: &[&str],
    val: Value,
) {
    if path.is_empty() {
        return;
    }

    let mut current = map;

    for (i, key) in path.iter().enumerate() {
        let key = key.to_string();

        if i == path.len() - 1 {
            current.insert(key, val);
            return;
        }

        current = current
            .entry(key)
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .expect("invalid JSON structure");
    }
}

fn infer_value(v: &str) -> Value {
    if v.eq_ignore_ascii_case("true") {
        return Value::Bool(true);
    }

    if v.eq_ignore_ascii_case("false") {
        return Value::Bool(false);
    }

    if let Ok(n) = v.parse::<i64>() {
        return Value::Number(n.into());
    }

    if let Ok(n) = v.parse::<f64>() {
        if let Some(num) = serde_json::Number::from_f64(n) {
            return Value::Number(num);
        }
    }

    Value::String(v.to_string())
}
