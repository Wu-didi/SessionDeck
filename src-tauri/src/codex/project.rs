use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct ProjectResolver {
    cache: HashMap<PathBuf, Option<String>>,
}

impl ProjectResolver {
    pub fn resolve(&mut self, cwd: Option<&str>) -> Option<String> {
        let path = PathBuf::from(cwd?);
        if let Some(cached) = self.cache.get(&path) {
            return cached.clone();
        }

        let project = project_name(&path, git_root(&path));
        self.cache.insert(path, project.clone());
        project
    }
}

fn project_name(path: &Path, repository_root: Option<PathBuf>) -> Option<String> {
    repository_root
        .as_deref()
        .and_then(Path::file_name)
        .or_else(|| path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.is_empty())
}

pub fn git_root(start: &Path) -> Option<PathBuf> {
    let mut current = if start.is_file() {
        start.parent()?
    } else {
        start
    };
    loop {
        if has_git_marker(current) {
            return Some(current.to_path_buf());
        }
        current = current.parent()?;
    }
}

fn has_git_marker(directory: &Path) -> bool {
    let marker = directory.join(".git");
    if marker.is_dir() {
        return marker.join("HEAD").is_file();
    }
    marker.is_file()
        && fs::read_to_string(marker)
            .map(|contents| contents.trim_start().starts_with("gitdir:"))
            .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn temp_path(label: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "sessiondeck-{label}-{}-{unique}",
            std::process::id()
        ))
    }

    #[test]
    fn resolves_project_from_nearest_git_root() {
        let root = temp_path("git-root");
        let nested = root.join("src/model");
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::write(root.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        fs::create_dir_all(&nested).unwrap();

        let mut resolver = ProjectResolver::default();
        assert_eq!(
            resolver.resolve(nested.to_str()),
            root.file_name()
                .and_then(|name| name.to_str())
                .map(str::to_owned)
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn falls_back_to_cwd_basename_without_git() {
        let root = PathBuf::from("/workspace/standalone-project");
        assert_eq!(
            project_name(&root, None),
            Some("standalone-project".to_owned())
        );
    }

    #[test]
    fn ignores_an_empty_dot_git_placeholder() {
        let root = temp_path("empty-git");
        fs::create_dir_all(root.join(".git")).unwrap();
        assert_ne!(git_root(&root), Some(root.clone()));
        fs::remove_dir_all(root).unwrap();
    }
}
