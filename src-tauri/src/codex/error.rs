use thiserror::Error;

#[derive(Debug, Error)]
pub enum CodexError {
    #[error("Codex CLI was not found on PATH or in a common install location; install Codex CLI or set CODEX_PATH")]
    ExecutableNotFound,
    #[error("failed to start Codex App Server: {0}")]
    Start(String),
    #[error("Codex App Server I/O failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("Codex App Server returned invalid data: {0}")]
    Protocol(String),
    #[error("Codex App Server request timed out")]
    Timeout,
    #[error("Codex App Server connection closed")]
    ConnectionClosed,
    #[error("Codex App Server error: {0}")]
    Rpc(String),
    #[error("failed to decode Codex response: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("Codex did not persist the requested session name")]
    RenameNotPersisted,
    #[error("session name cannot be empty")]
    EmptyName,
    #[error("message cannot be empty")]
    EmptyMessage,
    #[error("project directory does not exist or is not a directory: {0}")]
    InvalidProjectDirectory(String),
}

impl CodexError {
    pub fn retryable(&self) -> bool {
        matches!(
            self,
            Self::Start(_)
                | Self::Io(_)
                | Self::Protocol(_)
                | Self::Timeout
                | Self::ConnectionClosed
        )
    }
}
