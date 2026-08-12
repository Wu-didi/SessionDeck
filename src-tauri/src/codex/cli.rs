use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::error::CodexError;

fn executable_name() -> &'static str {
    if cfg!(windows) {
        "codex.exe"
    } else {
        "codex"
    }
}

pub fn find_codex_executable() -> Result<PathBuf, CodexError> {
    if let Some(configured) = env::var_os("CODEX_PATH") {
        let candidate = PathBuf::from(configured);
        if is_executable(&candidate) {
            return detected(candidate);
        }
    }

    if let Some(path) = env::var_os("PATH") {
        for directory in env::split_paths(&path) {
            let candidate = directory.join(executable_name());
            if is_executable(&candidate) {
                return detected(candidate);
            }
        }
    }

    // Desktop launchers often do not inherit the interactive shell PATH. Check
    // the common system, user npm, and NVM locations so an installed app can
    // still find the same Codex CLI that works in the user's terminal.
    for candidate in common_install_candidates() {
        if is_executable(&candidate) {
            return detected(candidate);
        }
    }

    Err(CodexError::ExecutableNotFound)
}

fn common_install_candidates() -> Vec<PathBuf> {
    let mut candidates = vec![
        PathBuf::from("/usr/local/bin").join(executable_name()),
        PathBuf::from("/usr/bin").join(executable_name()),
    ];

    let Some(home) = env::var_os("HOME").map(PathBuf::from) else {
        return candidates;
    };
    candidates.push(home.join(".local/bin").join(executable_name()));
    candidates.push(home.join(".npm-global/bin").join(executable_name()));

    let nvm_versions = home.join(".nvm/versions/node");
    if let Ok(entries) = std::fs::read_dir(nvm_versions) {
        let mut nvm_candidates = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path().join("bin").join(executable_name()))
            .collect::<Vec<_>>();
        nvm_candidates.sort_by(|a, b| b.cmp(a));
        candidates.extend(nvm_candidates);
    }

    candidates
}

fn is_executable(path: &Path) -> bool {
    let Ok(metadata) = path.metadata() else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn detected(candidate: PathBuf) -> Result<PathBuf, CodexError> {
    eprintln!(
        "[SessionDeck] Codex executable detected at {}",
        candidate.display()
    );
    Ok(candidate)
}

pub fn codex_version(executable: &Path) -> Option<String> {
    let mut command = Command::new(executable);
    command.arg("--version");
    configure_external_command(&mut command, executable);
    let output = command.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let version = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if version.is_empty() {
        None
    } else {
        Some(version)
    }
}

pub fn path_for_executable(executable: &Path) -> Option<OsString> {
    let parent = executable.parent()?.to_path_buf();
    let mut directories = vec![parent];
    if let Some(path) = env::var_os("PATH") {
        directories.extend(env::split_paths(&path));
    }
    env::join_paths(directories).ok()
}

pub fn configure_external_command(command: &mut Command, executable: &Path) {
    if let Some(path) = path_for_executable(executable) {
        command.env("PATH", path);
    }

    // linuxdeploy/AppImage adjusts these for the bundled GTK/WebKit process.
    // They must not leak into system executables (notably Ubuntu's Python-based
    // gnome-terminal launcher) or into the independently installed Codex CLI.
    for variable in [
        "APPDIR",
        "APPIMAGE",
        "ARGV0",
        "OWD",
        "PYTHONHOME",
        "PYTHONPATH",
        "LD_LIBRARY_PATH",
        "GTK_DATA_PREFIX",
        "GTK_EXE_PREFIX",
        "GTK_PATH",
        "GTK_IM_MODULE_FILE",
        "GTK_THEME",
        "APPIMAGE_GTK_THEME",
        "GDK_BACKEND",
        "GDK_PIXBUF_MODULE_FILE",
        "GIO_EXTRA_MODULES",
        "GSETTINGS_SCHEMA_DIR",
        "GI_TYPELIB_PATH",
        "GST_PLUGIN_PATH",
        "GST_PLUGIN_SYSTEM_PATH",
        "XDG_DATA_DIRS",
    ] {
        command.env_remove(variable);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_appimage_environment_for_external_processes() {
        let mut command = Command::new("/usr/bin/true");
        command
            .env("PYTHONHOME", "/tmp/AppDir/usr")
            .env("LD_LIBRARY_PATH", "/tmp/AppDir/usr/lib")
            .env("GSETTINGS_SCHEMA_DIR", "/tmp/AppDir/usr/share/schemas");

        configure_external_command(&mut command, Path::new("/opt/node/bin/codex"));

        for variable in ["PYTHONHOME", "LD_LIBRARY_PATH", "GSETTINGS_SCHEMA_DIR"] {
            let value = command
                .get_envs()
                .find(|(name, _)| *name == variable)
                .expect("the variable should be explicitly removed")
                .1;
            assert!(value.is_none());
        }
        let path = command
            .get_envs()
            .find(|(name, _)| *name == "PATH")
            .and_then(|(_, value)| value)
            .expect("PATH should be set");
        assert!(env::split_paths(path).next() == Some(PathBuf::from("/opt/node/bin")));
    }
}
