#![cfg_attr(not(feature = "desktop-app"), allow(dead_code))]

mod codex;
mod project_picker;
mod terminal;

#[cfg(feature = "desktop-app")]
use codex::{
    CodexManager, CodexSession, CreatedSession, PendingInteraction, RuntimeStatus,
    SessionConversation, StartedTurn,
};
#[cfg(feature = "desktop-app")]
use project_picker::select_project_directory;
#[cfg(feature = "desktop-app")]
use serde_json::Value;
#[cfg(feature = "desktop-app")]
use std::collections::HashMap;
#[cfg(feature = "desktop-app")]
use terminal::{build_resume_command, LinuxTerminalLauncher, ResumeLaunchResult, TerminalLauncher};

#[cfg(feature = "desktop-app")]
#[tauri::command]
fn runtime_status(manager: tauri::State<'_, CodexManager>) -> RuntimeStatus {
    manager.runtime_status()
}

#[cfg(feature = "desktop-app")]
#[tauri::command]
fn list_sessions(manager: tauri::State<'_, CodexManager>) -> Result<Vec<CodexSession>, String> {
    manager.list_sessions().map_err(|error| error.to_string())
}

#[cfg(feature = "desktop-app")]
#[tauri::command]
fn get_session(
    id: String,
    manager: tauri::State<'_, CodexManager>,
) -> Result<Option<CodexSession>, String> {
    manager.get_session(&id).map_err(|error| error.to_string())
}

#[cfg(feature = "desktop-app")]
#[tauri::command]
fn get_session_conversation(
    id: String,
    manager: tauri::State<'_, CodexManager>,
) -> Result<Option<SessionConversation>, String> {
    manager
        .get_conversation(&id)
        .map_err(|error| error.to_string())
}

#[cfg(feature = "desktop-app")]
#[tauri::command]
fn send_session_message(
    id: String,
    message: String,
    manager: tauri::State<'_, CodexManager>,
) -> Result<StartedTurn, String> {
    manager
        .send_message(&id, &message)
        .map_err(|error| error.to_string())
}

#[cfg(feature = "desktop-app")]
#[tauri::command]
fn create_session(
    cwd: String,
    message: String,
    manager: tauri::State<'_, CodexManager>,
) -> Result<CreatedSession, String> {
    manager
        .create_session(&cwd, &message)
        .map_err(|error| error.to_string())
}

#[cfg(feature = "desktop-app")]
#[tauri::command]
fn choose_project_directory(initial: Option<String>) -> Result<Option<String>, String> {
    select_project_directory(initial.as_deref())
}

#[cfg(feature = "desktop-app")]
#[tauri::command]
fn list_session_interactions(
    id: String,
    manager: tauri::State<'_, CodexManager>,
) -> Result<Vec<PendingInteraction>, String> {
    manager
        .pending_interactions(&id)
        .map_err(|error| error.to_string())
}

#[cfg(feature = "desktop-app")]
#[tauri::command]
fn resolve_session_interaction(
    request_id: String,
    action: String,
    answers: HashMap<String, Vec<String>>,
    form_data: Option<Value>,
    manager: tauri::State<'_, CodexManager>,
) -> Result<(), String> {
    manager
        .resolve_interaction(&request_id, &action, &answers, form_data)
        .map_err(|error| error.to_string())
}

#[cfg(feature = "desktop-app")]
#[tauri::command]
fn rename_session(
    id: String,
    name: String,
    manager: tauri::State<'_, CodexManager>,
) -> Result<(), String> {
    manager
        .rename_session(&id, &name)
        .map_err(|error| error.to_string())
}

#[cfg(feature = "desktop-app")]
#[tauri::command]
fn archive_session(id: String, manager: tauri::State<'_, CodexManager>) -> Result<(), String> {
    manager
        .archive_session(&id)
        .map_err(|error| error.to_string())
}

#[cfg(feature = "desktop-app")]
#[tauri::command]
fn unarchive_session(id: String, manager: tauri::State<'_, CodexManager>) -> Result<(), String> {
    manager
        .unarchive_session(&id)
        .map_err(|error| error.to_string())
}

#[cfg(feature = "desktop-app")]
#[tauri::command]
fn get_resume_command(id: String, cwd: Option<String>) -> String {
    build_resume_command(cwd.as_deref(), &id)
}

#[cfg(feature = "desktop-app")]
#[tauri::command]
fn resume_session(
    id: String,
    cwd: Option<String>,
    manager: tauri::State<'_, CodexManager>,
) -> ResumeLaunchResult {
    let missing_cwd = cwd
        .as_deref()
        .filter(|path| !std::path::Path::new(path).is_dir());
    let launch_cwd = if missing_cwd.is_some() {
        None
    } else {
        cwd.as_deref()
    };
    let command = build_resume_command(launch_cwd, &id);
    eprintln!("[SessionDeck] Resume requested for session {id}");

    let codex_executable = match manager.codex_executable() {
        Ok(executable) => executable,
        Err(error) => {
            return ResumeLaunchResult {
                launched: false,
                terminal: None,
                command,
                error: Some(error.to_string()),
            };
        }
    };

    match LinuxTerminalLauncher::detect() {
        Ok(launcher) => match launcher.launch(launch_cwd, &codex_executable, &id) {
            Ok(terminal) => ResumeLaunchResult {
                launched: true,
                terminal: Some(terminal),
                command,
                error: missing_cwd.map(|path| {
                    format!("The original working directory no longer exists ({path}); resumed without changing directory.")
                }),
            },
            Err(error) => ResumeLaunchResult {
                launched: false,
                terminal: None,
                command,
                error: Some(error.to_string()),
            },
        },
        Err(error) => ResumeLaunchResult {
            launched: false,
            terminal: None,
            command,
            error: Some(error.to_string()),
        },
    }
}

#[cfg(feature = "desktop-app")]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    eprintln!("[SessionDeck] Application startup");
    tauri::Builder::default()
        .manage(CodexManager::default())
        .invoke_handler(tauri::generate_handler![
            runtime_status,
            list_sessions,
            get_session,
            get_session_conversation,
            send_session_message,
            create_session,
            choose_project_directory,
            list_session_interactions,
            resolve_session_interaction,
            rename_session,
            archive_session,
            unarchive_session,
            get_resume_command,
            resume_session
        ])
        .run(tauri::generate_context!())
        .expect("error while running SessionDeck");
}
