use thiserror::Error;

/// All errors produced by the core crate.
#[derive(Debug, Error)]
pub enum Error {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("(de)serialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("cloud provider '{0}' is not configured: {1}")]
    ProviderNotConfigured(String, String),

    #[error("cloud provider error: {0}")]
    Cloud(String),

    #[error("backup format error: {0}")]
    Backup(String),

    #[error("unsupported backup schema version {found} (this build supports up to {max})")]
    UnsupportedBackup { found: u32, max: u32 },

    #[error("not found: {0}")]
    NotFound(String),

    #[error("invalid input: {0}")]
    Invalid(String),
}

pub type Result<T> = std::result::Result<T, Error>;
