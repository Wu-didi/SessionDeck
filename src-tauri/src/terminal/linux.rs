use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::codex::configure_external_command;

use super::{TerminalLaunchError, TerminalLauncher};

#[derive(Debug, Clone, Copy)]
enum TerminalKind {
    Gnome,
    Konsole,
    Kitty,
    WezTerm,
    Alacritty,
    XTerminalEmulator,
}

impl TerminalKind {
    fn executable(self) -> &'static str {
        match self {
            Self::Gnome => "gnome-terminal",
            Self::Konsole => "konsole",
            Self::Kitty => "kitty",
            Self::WezTerm => "wezterm",
            Self::Alacritty => "alacritty",
            Self::XTerminalEmulator => "x-terminal-emulator",
        }
    }

    fn display_name(self) -> &'static str {
        match self {
            Self::Gnome => "GNOME Terminal",
            Self::Konsole => "Konsole",
            Self::Kitty => "Kitty",
            Self::WezTerm => "WezTerm",
            Self::Alacritty => "Alacritty",
            Self::XTerminalEmulator => "System Terminal",
        }
    }
}

pub struct LinuxTerminalLauncher {
    kind: TerminalKind,
    executable: PathBuf,
}

impl LinuxTerminalLauncher {
    pub fn detect() -> Result<Self, TerminalLaunchError> {
        let candidates = [
            TerminalKind::Gnome,
            TerminalKind::Konsole,
            TerminalKind::Kitty,
            TerminalKind::WezTerm,
            TerminalKind::Alacritty,
            TerminalKind::XTerminalEmulator,
        ];
        for kind in candidates {
            if let Some(executable) = find_executable(kind.executable()) {
                eprintln!("[SessionDeck] Terminal detected: {}", kind.display_name());
                return Ok(Self { kind, executable });
            }
        }
        Err(TerminalLaunchError::NotFound)
    }
}

impl TerminalLauncher for LinuxTerminalLauncher {
    fn launch(
        &self,
        cwd: Option<&str>,
        codex_executable: &Path,
        session_id: &str,
    ) -> Result<String, TerminalLaunchError> {
        if let Some(cwd) = cwd {
            if !Path::new(cwd).is_dir() {
                return Err(TerminalLaunchError::MissingCwd(cwd.to_owned()));
            }
        }

        let mut command = Command::new(&self.executable);
        configure_external_command(&mut command, codex_executable);
        match self.kind {
            TerminalKind::Gnome => {
                if let Some(cwd) = cwd {
                    command.args(["--working-directory", cwd]);
                }
                command
                    .arg("--")
                    .arg(codex_executable)
                    .args(["resume", "--", session_id]);
            }
            TerminalKind::Konsole => {
                if let Some(cwd) = cwd {
                    command.args(["--workdir", cwd]);
                }
                command
                    .arg("-e")
                    .arg(codex_executable)
                    .args(["resume", "--", session_id]);
            }
            TerminalKind::Kitty => {
                if let Some(cwd) = cwd {
                    command.args(["--directory", cwd]);
                }
                command
                    .arg(codex_executable)
                    .args(["resume", "--", session_id]);
            }
            TerminalKind::WezTerm => {
                command.arg("start");
                if let Some(cwd) = cwd {
                    command.args(["--cwd", cwd]);
                }
                command
                    .arg("--")
                    .arg(codex_executable)
                    .args(["resume", "--", session_id]);
            }
            TerminalKind::Alacritty => {
                if let Some(cwd) = cwd {
                    command.args(["--working-directory", cwd]);
                }
                command
                    .arg("-e")
                    .arg(codex_executable)
                    .args(["resume", "--", session_id]);
            }
            TerminalKind::XTerminalEmulator => {
                if let Some(cwd) = cwd {
                    command.current_dir(cwd);
                }
                command
                    .arg("-e")
                    .arg(codex_executable)
                    .args(["resume", "--", session_id]);
            }
        }

        command
            .spawn()
            .map_err(|source| TerminalLaunchError::Launch {
                terminal: self.kind.display_name().to_owned(),
                source,
            })?;
        Ok(self.kind.display_name().to_owned())
    }
}

fn find_executable(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    env::split_paths(&path)
        .map(|directory| directory.join(name))
        .find(|candidate| candidate.is_file())
}
