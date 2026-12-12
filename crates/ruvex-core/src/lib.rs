//! Shared domain errors, safe paths, configuration and catalog persistence.
pub mod config;
pub mod paths;
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Invalid(String),
    #[error("filesystem operation failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid configuration: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("cannot serialize configuration: {0}")]
    Serialize(#[from] toml::ser::Error),
}
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hook {
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default = "hook_timeout")]
    pub timeout_seconds: u64,
}
fn hook_timeout() -> u64 {
    60
}

pub fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}
