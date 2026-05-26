use serde::Serialize;

use crate::builder::FileFormat;

pub fn debug_print_config<T: Serialize>(
    config: &T,
    format: FileFormat,
) {
    if !cfg!(debug_assertions) {
        return;
    }

    let output = match format {
        FileFormat::Toml => {
            toml::to_string_pretty(config)
                .map_err(|e| e.to_string())
        }

        FileFormat::Json => {
            serde_json::to_string_pretty(config)
                .map_err(|e| e.to_string())
        }

        FileFormat::Yaml => {
            serde_yaml::to_string(config)
                .map_err(|e| e.to_string())
        }
    };

    match output {
        Ok(text) => eprintln!("{text}"),
        Err(err) => eprintln!("Failed to serialize config: {err}")
    }
}











