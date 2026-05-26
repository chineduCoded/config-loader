use std::fs::File;
use std::io::Write;

use serde::Deserialize;
use tempfile::tempdir;
use validator::Validate;

use config_loader::{
    builder::{ConfigLoaderBuilder, FileFormat},
};

#[derive(Debug, Deserialize, Validate)]
struct TestConfig {
    #[validate(nested)]
    server: ServerConfig,

    #[validate(nested)]
    database: DatabaseConfig,
}

#[derive(Debug, Deserialize, Validate)]
struct ServerConfig {
    #[validate(length(min = 1))]
    host: String,

    #[validate(range(min = 1))]
    port: u16,
}

#[derive(Debug, Deserialize, Validate)]
struct DatabaseConfig {
    #[validate(length(min = 1))]
    url: String,

    pool_size: Option<u32>,
}

#[test]
fn file_and_env_merge_precedence() {
    // Create temporary config file
    let temp_dir = tempdir().expect("create temp dir");

    let config_path = temp_dir.path().join("config.toml");

    let mut file = File::create(&config_path)
        .expect("create config file");

    writeln!(
        file,
        r#"
[server]
host = "0.0.0.0"
port = 8000

[database]
url = "sqlite:///file.db"
pool_size = 5
"#
    )
    .expect("write config file");

    // Environment variables should override file values
    unsafe {
        std::env::set_var("APP__server__port", "9000");
        std::env::set_var(
            "APP__database__url",
            "postgres://env.db",
        );
    }

    let loader = ConfigLoaderBuilder::new()
        .add_file(&config_path, FileFormat::Toml)
        .add_env("APP__")
        .build();

    let config: TestConfig = loader
        .load()
        .expect("load configuration");

    // Environment overrides file
    assert_eq!(config.server.port, 9000);
    assert_eq!(config.database.url, "postgres://env.db");

    // File-only values remain intact
    assert_eq!(config.server.host, "0.0.0.0");
    assert_eq!(config.database.pool_size, Some(5));

    // Cleanup environment variables
    unsafe {
        std::env::remove_var("APP__server__port");
        std::env::remove_var("APP__database__url");
    }
}

#[test]
fn loads_from_file_only() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.toml");

    std::fs::write(
        &file,
        r#"
[server]
host = "127.0.0.1"
port = 8080

[database]
url = "sqlite://local.db"
pool_size = 5
"#,
    )
    .unwrap();

    let loader = ConfigLoaderBuilder::new()
        .add_file(file, FileFormat::Toml)
        .build();

    let cfg: TestConfig = loader.load().unwrap();

    assert_eq!(cfg.server.host, "127.0.0.1");
    assert_eq!(cfg.server.port, 8080);
    assert_eq!(cfg.database.pool_size, Some(5));
}

#[test]
fn empty_env_source_is_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.toml");

    std::fs::write(
        &file,
        r#"
[server]
host = "localhost"
port = 8080

[database]
url = "sqlite://file.db"
"#,
    )
    .unwrap();

    // no env vars set

    let loader = ConfigLoaderBuilder::new()
        .add_file(file, FileFormat::Toml)
        .add_env("APP__")
        .build();

    let cfg: TestConfig = loader.load().unwrap();

    assert_eq!(cfg.server.port, 8080);
}

#[test]
fn invalid_config_fails_validation() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.toml");

    std::fs::write(
        &file,
        r#"
[server]
host = ""
port = 0

[database]
url = ""
"#,
    )
    .unwrap();

    let loader = ConfigLoaderBuilder::new()
        .add_file(file, FileFormat::Toml)
        .build();

    let result: Result<TestConfig, _> = loader.load();

    assert!(result.is_err());
}

#[test]
fn multiple_file_sources_precedence() {
    let dir = tempfile::tempdir().unwrap();

    let base = dir.path().join("base.toml");
    let override_file = dir.path().join("override.toml");

    std::fs::write(
        &base,
        r#"
[server]
host = "base"
port = 1000
"#,
    )
    .unwrap();

    std::fs::write(
        &override_file,
        r#"
[server]
port = 2000

[database]
url = "sqlite://base.db"
pool_size = 5
"#,
    )
    .unwrap();

    let loader = ConfigLoaderBuilder::new()
        .add_file(base, FileFormat::Toml)
        .add_file(override_file, FileFormat::Toml)
        .build();

    let cfg: TestConfig = loader.load().unwrap();

    assert_eq!(cfg.server.host, "base");
    assert_eq!(cfg.server.port, 2000); // override wins
}
