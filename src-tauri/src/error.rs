use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("repository path does not exist: {0}")]
    MissingRepository(String),
    #[error("path is outside repository: {0}")]
    PathOutsideRepository(String),
    #[error("Git failed: {0}")]
    Git(String),
    #[error("could not launch Neovim: {0}")]
    Neovim(String),
    #[error("Codex explanation failed: {0}")]
    Codex(String),
    #[error("repository watcher failed: {0}")]
    Watch(String),
    #[error("knowledge catalog: {0}")]
    Knowledge(String),
    #[error("knowledge database: {0}")]
    KnowledgeDatabase(#[from] rusqlite::Error),
    #[error("filesystem error: {0}")]
    Io(#[from] std::io::Error),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
