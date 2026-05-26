#![allow(unused)]
use config_loader::{
    builder::{ConfigLoaderBuilder, FileFormat}, 
    config::AppConfig, 
    loader::ConfigLoader,  
    source::ConfigSource, utils::debug_print_config,
};

fn main() -> anyhow::Result<()> {
    let config: AppConfig = ConfigLoaderBuilder::new()
        .add_file("config.toml", FileFormat::Toml)
        .add_env("APP")
        .build()
        .load()?;

    debug_print_config(&config, FileFormat::Toml);

    Ok(())
}
