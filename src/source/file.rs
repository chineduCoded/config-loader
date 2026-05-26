use std::{fs, path::{Path, PathBuf}};

use crate::{
    builder::FileFormat, 
    error::AppResult, 
    source::{ConfigSource, SourceKind},
};

#[derive(Debug, Clone)]
pub struct FileSource {
    path: PathBuf,
    format: FileFormat,
}

impl FileSource {
    pub fn new(path: impl AsRef<Path>, format: FileFormat) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
            format,
        }
    }
}

impl ConfigSource for FileSource {
    fn name(&self) -> &'static str {
        "file"
    }

    fn kind(&self) -> SourceKind {
        SourceKind::File(self.format)
    }

    fn load(&self) -> AppResult<String> {
        Ok(fs::read_to_string(&self.path)?)
    }
}
