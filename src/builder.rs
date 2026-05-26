use crate::{
    loader::ConfigLoader,
    source::{
        ConfigSource,
        env::EnvSource,
        file::FileSource,
    },
};


#[non_exhaustive]
#[derive(Debug, Clone, Copy)]
pub enum FileFormat {
    Toml,
    Json,
    Yaml,
}

#[derive(Default)]
pub struct ConfigLoaderBuilder {
    sources: Vec<Box<dyn ConfigSource>>,
}

impl ConfigLoaderBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_file(
        mut self,
        path: impl AsRef<std::path::Path>,
        format: FileFormat,
    ) -> Self {
        self.sources.push(Box::new(FileSource::new(path, format)));
        self
    }

    pub fn add_env(
        mut self,
        prefix: impl Into<String>,
    ) -> Self {
        self.sources.push(Box::new(EnvSource::new(prefix)));
        self
    }

    pub fn with_source<S: ConfigSource + 'static>(mut self, source: S) -> Self {
        self.sources.push(Box::new(source));
        self
    }

    pub fn build(self) -> ConfigLoader {
        ConfigLoader::new(self.sources)
    }
}
