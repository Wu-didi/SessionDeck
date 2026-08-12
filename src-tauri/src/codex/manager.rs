use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use super::app_server::AppServerClient;
use super::cli::{codex_version, find_codex_executable};
use super::error::CodexError;
use super::model::{
    CodexSession, CreatedSession, PendingInteraction, RuntimeStatus, SessionConversation,
    StartedTurn,
};
use super::project::ProjectResolver;
use serde_json::Value;
use std::collections::HashMap;

pub struct CodexManager {
    client: Mutex<Option<AppServerClient>>,
    next_user_message_id: AtomicU64,
}

impl Default for CodexManager {
    fn default() -> Self {
        Self {
            client: Mutex::new(None),
            next_user_message_id: AtomicU64::new(1),
        }
    }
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
        let raw = match self.with_client(|client| client.read_thread(id, false)) {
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

    pub fn get_conversation(&self, id: &str) -> Result<Option<SessionConversation>, CodexError> {
        eprintln!("[SessionDeck] Loading conversation for session {id}");
        let raw = match self.with_client(|client| client.read_thread(id, true)) {
            Ok(raw) => raw,
            Err(CodexError::Rpc(message)) if message.to_ascii_lowercase().contains("not found") => {
                return Ok(None)
            }
            Err(error) => return Err(error),
        };
        let conversation = SessionConversation::from_raw(raw);
        eprintln!(
            "[SessionDeck] Loaded {} turns and {} dialogue messages",
            conversation.turns.len(),
            conversation.item_count
        );
        Ok(Some(conversation))
    }

    pub fn send_message(&self, id: &str, message: &str) -> Result<StartedTurn, CodexError> {
        let message = message.trim();
        if message.is_empty() {
            return Err(CodexError::EmptyMessage);
        }
        let client_message_id = self.next_client_message_id();
        eprintln!(
            "[SessionDeck] Starting chat turn for session {id} ({} bytes)",
            message.len()
        );
        self.with_client(|client| client.start_turn(id, message, &client_message_id))
    }

    pub fn create_session(&self, cwd: &str, message: &str) -> Result<CreatedSession, CodexError> {
        let cwd = std::path::Path::new(cwd);
        if !cwd.is_absolute() || !cwd.is_dir() {
            return Err(CodexError::InvalidProjectDirectory(
                cwd.display().to_string(),
            ));
        }
        let message = message.trim();
        if message.is_empty() {
            return Err(CodexError::EmptyMessage);
        }
        let cwd = cwd.to_string_lossy();
        let client_message_id = self.next_client_message_id();
        eprintln!(
            "[SessionDeck] Creating session in project directory ({} path bytes, {} message bytes)",
            cwd.len(),
            message.len()
        );
        self.with_client(|client| client.create_thread(&cwd, message, &client_message_id))
    }

    fn next_client_message_id(&self) -> String {
        let sequence = self.next_user_message_id.fetch_add(1, Ordering::Relaxed);
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        format!("sessiondeck-{}-{timestamp}-{sequence}", std::process::id())
    }

    pub fn pending_interactions(&self, id: &str) -> Result<Vec<PendingInteraction>, CodexError> {
        self.with_client(|client| client.pending_interactions(id))
    }

    pub fn resolve_interaction(
        &self,
        request_id: &str,
        action: &str,
        answers: &HashMap<String, Vec<String>>,
        form_data: Option<Value>,
    ) -> Result<(), CodexError> {
        eprintln!("[SessionDeck] Resolving App Server interaction ({action})");
        self.with_client(|client| {
            client.resolve_interaction(request_id, action, answers, form_data.clone())
        })
    }

    pub fn rename_session(&self, id: &str, name: &str) -> Result<(), CodexError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(CodexError::EmptyName);
        }
        eprintln!("[SessionDeck] Renaming session {id}");
        self.with_client(|client| client.rename_thread(id, name))?;
        let persisted = self.with_client(|client| client.read_thread(id, false))?;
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
    fn rejects_an_invalid_project_before_connecting_to_codex() {
        let manager = CodexManager::default();
        let error = manager
            .create_session("relative/project", "hello")
            .expect_err("a relative project path must be rejected");
        assert!(matches!(error, CodexError::InvalidProjectDirectory(_)));
    }

    #[test]
    fn rejects_an_empty_first_message_before_connecting_to_codex() {
        let manager = CodexManager::default();
        let error = manager
            .create_session("/tmp", "   ")
            .expect_err("an empty first message must be rejected");
        assert!(matches!(error, CodexError::EmptyMessage));
    }

    #[test]
    #[ignore = "write-enabled live test; creates a real local Codex session and sends one prompt"]
    fn creates_a_real_session_and_receives_the_first_reply() {
        use std::thread;
        use std::time::Duration;

        let manager = CodexManager::default();
        let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("the Tauri crate should live inside the project");
        let created = manager
            .create_session(
                project.to_str().expect("the project path should be UTF-8"),
                "Reply with exactly: SessionDeck new conversation works.",
            )
            .expect("the live session should be created");
        assert!(!created.session_id.is_empty());
        assert!(!created.turn_id.is_empty());

        for _ in 0..90 {
            thread::sleep(Duration::from_secs(1));
            let conversation = manager
                .get_conversation(&created.session_id)
                .expect("the live session should remain readable")
                .expect("the created session should exist");
            let Some(turn) = conversation
                .turns
                .iter()
                .find(|turn| turn.id == created.turn_id)
            else {
                continue;
            };
            if turn.status.to_ascii_lowercase() == "inprogress" {
                continue;
            }
            assert!(turn.items.iter().any(|item| item.role == "user"));
            assert!(turn.items.iter().any(|item| item.role == "assistant"));
            return;
        }

        panic!("Codex did not finish the first reply within 90 seconds");
    }

    #[test]
    #[ignore = "read-only live test; requires an installed Codex CLI and local session index"]
    fn lists_and_reads_a_real_local_session_without_mutation() {
        let manager = CodexManager::default();
        let sessions = manager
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

        let selected = sessions.first().expect("expected a recent session");
        let conversation = manager
            .get_conversation(&selected.id)
            .expect("conversation history should be readable")
            .expect("the selected session should still exist");
        assert_eq!(conversation.session_id, selected.id);
        assert!(!conversation.turns.is_empty());
        assert!(conversation.item_count > 0);
        assert_eq!(
            conversation.item_count,
            conversation
                .turns
                .iter()
                .map(|turn| turn.items.len())
                .sum::<usize>()
        );
    }
}
