use std::path::{Path, PathBuf};
use std::process::Command;

use crate::codex::configure_external_command;

pub fn select_project_directory(initial: Option<&str>) -> Result<Option<String>, String> {
    let picker = ["/usr/bin/zenity", "/usr/bin/kdialog"]
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
        .ok_or_else(|| "No supported native directory picker was found.".to_owned())?;

    let mut command = Command::new(&picker);
    if picker.file_name().and_then(|name| name.to_str()) == Some("zenity") {
        command.args([
            "--file-selection",
            "--directory",
            "--title=Choose a project directory",
        ]);
        if let Some(initial) = valid_initial(initial) {
            let filename = format!("{}/", initial.trim_end_matches('/'));
            command.arg(format!("--filename={filename}"));
        }
    } else {
        command.args(["--getexistingdirectory", initial.unwrap_or_default()]);
        command.arg("--title").arg("Choose a project directory");
    }
    configure_external_command(&mut command, &picker);
    let output = command
        .output()
        .map_err(|error| format!("Unable to open the directory picker: {error}"))?;
    if !output.status.success() {
        return if output.status.code() == Some(1) {
            Ok(None)
        } else {
            Err("The directory picker closed unexpectedly.".to_owned())
        };
    }
    let selected = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if selected.is_empty() {
        Ok(None)
    } else if Path::new(&selected).is_dir() {
        Ok(Some(selected))
    } else {
        Err("The selected project directory no longer exists.".to_owned())
    }
}

fn valid_initial(initial: Option<&str>) -> Option<&str> {
    initial.filter(|path| Path::new(path).is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_existing_directories_as_picker_defaults() {
        assert_eq!(valid_initial(Some("/tmp")), Some("/tmp"));
        assert_eq!(valid_initial(Some("/definitely/missing")), None);
        assert_eq!(valid_initial(None), None);
    }
}
