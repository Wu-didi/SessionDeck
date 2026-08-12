use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawGitInfo {
    #[serde(default)]
    pub sha: Option<String>,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub origin_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawThread {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub preview: Option<String>,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub created_at: Option<i64>,
    #[serde(default)]
    pub updated_at: Option<i64>,
    #[serde(default)]
    pub git_info: Option<RawGitInfo>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GitMetadata {
    pub sha: Option<String>,
    pub branch: Option<String>,
    pub origin_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CodexSession {
    pub id: String,
    pub name: Option<String>,
    pub preview: Option<String>,
    pub cwd: Option<String>,
    pub created_at: Option<i64>,
    pub updated_at: Option<i64>,
    pub git: Option<GitMetadata>,
    pub pinned: bool,
    pub archived: bool,
    pub project_name: Option<String>,
}

impl CodexSession {
    pub fn from_raw(raw: RawThread, archived: bool, project_name: Option<String>) -> Self {
        Self {
            id: raw.id,
            name: raw.name.filter(|name| !name.trim().is_empty()),
            preview: raw.preview.filter(|preview| !preview.trim().is_empty()),
            cwd: raw.cwd,
            created_at: raw.created_at.map(seconds_to_milliseconds),
            updated_at: raw.updated_at.map(seconds_to_milliseconds),
            git: raw.git_info.map(|git| GitMetadata {
                sha: git.sha,
                branch: git.branch,
                origin_url: git.origin_url,
            }),
            pinned: false,
            archived,
            project_name,
        }
    }
}

fn seconds_to_milliseconds(timestamp: i64) -> i64 {
    timestamp.saturating_mul(1_000)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeStatus {
    pub codex_found: bool,
    pub codex_version: Option<String>,
    pub app_server_available: bool,
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_raw_thread_into_normalized_session() {
        let raw: RawThread = serde_json::from_value(serde_json::json!({
            "id": "019c-test",
            "name": "Progressive Noise",
            "preview": "Modify correlated Gaussian noise",
            "cwd": "/workspace/pi05/src",
            "createdAt": 1_700_000_000,
            "updatedAt": 1_700_000_100,
            "gitInfo": {
                "sha": "abc123",
                "branch": "exp/noise",
                "originUrl": "git@example.com:pi05.git"
            },
            "unrelatedServerField": true
        }))
        .expect("raw thread should decode");

        let session = CodexSession::from_raw(raw, false, Some("pi05".into()));
        assert_eq!(session.id, "019c-test");
        assert_eq!(session.updated_at, Some(1_700_000_100_000));
        assert_eq!(session.project_name.as_deref(), Some("pi05"));
        assert_eq!(
            session.git.and_then(|git| git.branch).as_deref(),
            Some("exp/noise")
        );
        assert!(!session.archived);
    }
}
