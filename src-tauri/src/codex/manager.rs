use std::sync::Mutex;

use super::app_server::AppServerClient;
use super::cli::{codex_version, find_codex_executable};
use super::error::CodexError;
use super::model::{CodexSession, RuntimeStatus};
use super::project::ProjectResolver;

#[derive(Default)]
pub struct CodexManager {
    client: Mutex<Option<AppServerClient>>,
}

impl CodexManager {
    pub fn codex_executable(&self) -> Result<std::path::PathBuf, CodexError> {
        find_codex_executable()
    }

    fn with_client<T, F>(&self, operation: F) -> Result<T, CodexError>
    where
        F: Fn(&AppServerClient) -> Result<T, CodexError>,
    {
        let mut client = self
            .client
            .lock()
            .map_err(|_| CodexError::Protocol("client lock was poisoned".into()))?;
        if client.is_none() {
            *client = Some(AppServerClient::start(find_codex_executable()?)?);
        }

        let first = operation(client.as_ref().expect("client initialized"));
        match first {
            Err(error) if error.retryable() => {
                eprintln!("[SessionDeck] App Server connection failed; reconnecting");
                *client = Some(AppServerClient::start(find_codex_executable()?)?);
                operation(client.as_ref().expect("client reinitialized"))
            }
            result => result,
        }
    }

    pub fn runtime_status(&self) -> RuntimeStatus {
        let executable = match find_codex_executable() {
            Ok(executable) => executable,
            Err(error) => {
                return RuntimeStatus {
                    codex_found: false,
                    codex_version: None,
                    app_server_available: false,
                    error: Some(error.to_string()),
                };
            }
        };
        let version = codex_version(&executable);
        if let Some(version) = &version {
            eprintln!("[SessionDeck] Codex version: {version}");
        }
        let connection = self.with_client(|_| Ok(()));
        RuntimeStatus {
            codex_found: true,
            codex_version: version,
            app_server_available: connection.is_ok(),
            error: connection.err().map(|error| error.to_string()),
        }
    }

    pub fn list_sessions(&self) -> Result<Vec<CodexSession>, CodexError> {
        eprintln!("[SessionDeck] Refreshing sessions");
        let (active, archived) = self
            .with_client(|client| Ok((client.list_threads(false)?, client.list_threads(true)?)))?;
        let mut resolver = ProjectResolver::default();
        let mut sessions = Vec::with_capacity(active.len() + archived.len());
        for thread in active {
            let project = resolver.resolve(thread.cwd.as_deref());
            sessions.push(CodexSession::from_raw(thread, false, project));
        }
        for thread in archived {
            let project = resolver.resolve(thread.cwd.as_deref());
            sessions.push(CodexSession::from_raw(thread, true, project));
        }
        sessions.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        eprintln!("[SessionDeck] Loaded {} sessions", sessions.len());
        Ok(sessions)
    }

    pub fn get_session(&self, id: &str) -> Result<Option<CodexSession>, CodexError> {
        let raw = match self.with_client(|client| client.read_thread(id)) {
            Ok(raw) => raw,
            Err(CodexError::Rpc(message)) if message.to_ascii_lowercase().contains("not found") => {
                return Ok(None)
            }
            Err(error) => return Err(error),
        };
        let mut resolver = ProjectResolver::default();
        let project = resolver.resolve(raw.cwd.as_deref());
        Ok(Some(CodexSession::from_raw(raw, false, project)))
    }

    pub fn rename_session(&self, id: &str, name: &str) -> Result<(), CodexError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(CodexError::EmptyName);
        }
        eprintln!("[SessionDeck] Renaming session {id}");
        self.with_client(|client| client.rename_thread(id, name))?;
        let persisted = self.with_client(|client| client.read_thread(id))?;
        if persisted.name.as_deref() != Some(name) {
            return Err(CodexError::RenameNotPersisted);
        }
        Ok(())
    }

    pub fn archive_session(&self, id: &str) -> Result<(), CodexError> {
        eprintln!("[SessionDeck] Archiving session {id}");
        self.with_client(|client| client.archive_thread(id))
    }

    pub fn unarchive_session(&self, id: &str) -> Result<(), CodexError> {
        eprintln!("[SessionDeck] Unarchiving session {id}");
        self.with_client(|client| client.unarchive_thread(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "read-only live test; requires an installed Codex CLI and local session index"]
    fn lists_real_local_sessions_without_mutation() {
        let sessions = CodexManager::default()
            .list_sessions()
            .expect("local Codex sessions should be readable");
        assert!(
            !sessions.is_empty(),
            "expected at least one local Codex session"
        );
        assert!(sessions.iter().all(|session| !session.id.is_empty()));
        assert!(sessions.iter().any(|session| session.cwd.is_some()));
        assert!(sessions
            .windows(2)
            .all(|pair| pair[0].updated_at >= pair[1].updated_at));
    }
}
