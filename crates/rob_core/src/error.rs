use std::path::PathBuf;
use thiserror::Error;

/// Unified error type for the ROB RUN Companion application.
#[derive(Debug, Error)]
pub enum RobError {
    #[error("I/O error at '{path}': {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Failed to parse TOML configuration: {0}")]
    TomlDeserialize(#[from] toml::de::Error),

    #[error("Failed to serialize TOML configuration: {0}")]
    TomlSerialize(#[from] toml::ser::Error),

    #[error("Failed to parse JSON data: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Preset '{0}' not found")]
    PresetNotFound(String),
}

pub type Result<T> = std::result::Result<T, RobError>;

impl RobError {
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}
