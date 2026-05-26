pub mod env;
pub mod file;

use crate::{builder::FileFormat, error::AppResult};

#[derive(Debug, Clone, Copy)]
pub enum SourceKind {
    File(FileFormat),
    Env,
}

pub trait ConfigSource: Send + Sync {
    fn name(&self) -> &'static str;

    fn kind(&self) -> SourceKind;

    fn load(&self) -> AppResult<String>;
}
