mod linux;

#[cfg(feature = "desktop-app")]
pub use linux::LinuxTerminalLauncher;
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TerminalLaunchError {
    #[error("no supported terminal was found (tried GNOME Terminal, Konsole, Kitty, WezTerm, Alacritty, and x-terminal-emulator)")]
    NotFound,
    #[error("the original working directory does not exist: {0}")]
    MissingCwd(String),
    #[error("failed to launch {terminal}: {source}")]
    Launch {
        terminal: String,
        #[source]
        source: std::io::Error,
    },
}

pub trait TerminalLauncher {
    fn launch(
        &self,
        cwd: Option<&str>,
        codex_executable: &std::path::Path,
        session_id: &str,
    ) -> Result<String, TerminalLaunchError>;
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeLaunchResult {
    pub launched: bool,
    pub terminal: Option<String>,
    pub command: String,
    pub error: Option<String>,
}

pub fn build_resume_command(cwd: Option<&str>, session_id: &str) -> String {
    let resume = format!("codex resume -- {}", shell_escape(session_id));
    match cwd.filter(|cwd| !cwd.is_empty()) {
        Some(cwd) => format!("cd -- {} && {resume}", shell_escape(cwd)),
        None => resume,
    }
}

pub fn shell_escape(value: &str) -> String {
    if !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(
                    byte,
                    b'_' | b'@' | b'%' | b'+' | b'=' | b':' | b',' | b'.' | b'/' | b'-'
                )
        })
    {
        return value.to_owned();
    }
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_shell_arguments_without_interpolation() {
        assert_eq!(shell_escape("/workspace/pi 05"), "'/workspace/pi 05'");
        assert_eq!(shell_escape("a'b"), "'a'\"'\"'b'");
        assert_eq!(shell_escape("$(touch /tmp/nope)"), "'$(touch /tmp/nope)'");
    }

    #[test]
    fn generates_resume_command_with_original_cwd_and_exact_id() {
        assert_eq!(
            build_resume_command(Some("/workspace/pi 05"), "019c-session"),
            "cd -- '/workspace/pi 05' && codex resume -- 019c-session"
        );
        assert_eq!(
            build_resume_command(None, "019c-session"),
            "codex resume -- 019c-session"
        );
    }
}
