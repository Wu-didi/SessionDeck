use serde::{Deserialize, Serialize};
use serde_json::Value;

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
    #[serde(default)]
    pub turns: Vec<RawTurn>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawTurn {
    pub id: String,
    #[serde(default = "unknown_status")]
    pub status: String,
    #[serde(default)]
    pub items: Vec<Value>,
    #[serde(default)]
    pub error: Option<RawTurnError>,
    #[serde(default)]
    pub started_at: Option<i64>,
    #[serde(default)]
    pub completed_at: Option<i64>,
    #[serde(default)]
    pub duration_ms: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawTurnError {
    pub message: String,
}

fn unknown_status() -> String {
    "unknown".to_owned()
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

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SessionConversation {
    pub session_id: String,
    pub turns: Vec<ConversationTurn>,
    pub item_count: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartedTurn {
    pub turn_id: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatedSession {
    pub session_id: String,
    pub turn_id: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PendingInteraction {
    pub request_id: String,
    pub thread_id: String,
    pub turn_id: Option<String>,
    pub kind: String,
    pub title: String,
    pub reason: Option<String>,
    pub command: Option<String>,
    pub cwd: Option<String>,
    pub details: Vec<ConversationMetadata>,
    pub available_actions: Vec<String>,
    pub questions: Vec<InteractionQuestion>,
    pub started_at_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InteractionQuestion {
    pub id: String,
    pub header: String,
    pub question: String,
    pub is_secret: bool,
    pub options: Vec<InteractionOption>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InteractionOption {
    pub label: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConversationTurn {
    pub id: String,
    pub status: String,
    pub started_at: Option<i64>,
    pub completed_at: Option<i64>,
    pub duration_ms: Option<i64>,
    pub error: Option<String>,
    pub items: Vec<ConversationItem>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConversationItem {
    pub id: Option<String>,
    pub kind: String,
    pub role: String,
    pub title: String,
    pub status: Option<String>,
    pub metadata: Vec<ConversationMetadata>,
    pub blocks: Vec<ConversationBlock>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConversationMetadata {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConversationBlock {
    pub kind: String,
    pub label: Option<String>,
    pub content: String,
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

impl SessionConversation {
    pub fn from_raw(raw: RawThread) -> Self {
        let turns = raw
            .turns
            .into_iter()
            .map(ConversationTurn::from_raw)
            .collect::<Vec<_>>();
        let item_count = turns.iter().map(|turn| turn.items.len()).sum();
        Self {
            session_id: raw.id,
            turns,
            item_count,
        }
    }
}

impl ConversationTurn {
    fn from_raw(raw: RawTurn) -> Self {
        let items = raw
            .items
            .iter()
            .filter(|item| {
                matches!(
                    item.get("type").and_then(Value::as_str),
                    Some("userMessage" | "agentMessage")
                )
            })
            .map(normalize_item)
            .collect();
        Self {
            id: raw.id,
            status: raw.status,
            started_at: raw.started_at.map(seconds_to_milliseconds),
            completed_at: raw.completed_at.map(seconds_to_milliseconds),
            duration_ms: raw.duration_ms,
            error: raw.error.map(|error| error.message),
            items,
        }
    }
}

fn normalize_item(item: &Value) -> ConversationItem {
    let kind = string_field(item, "type").unwrap_or_else(|| "unknown".to_owned());
    let id = string_field(item, "id");
    match kind.as_str() {
        "userMessage" => ConversationItem {
            id,
            kind,
            role: "user".to_owned(),
            title: "You".to_owned(),
            status: None,
            metadata: Vec::new(),
            blocks: normalize_user_content(item.get("content")),
        },
        "agentMessage" => ConversationItem {
            id,
            kind,
            role: "assistant".to_owned(),
            title: "Codex".to_owned(),
            status: None,
            metadata: metadata_if("Phase", string_field(item, "phase")),
            blocks: text_block("markdown", None, string_field(item, "text")),
        },
        "hookPrompt" => ConversationItem {
            id,
            kind,
            role: "system".to_owned(),
            title: "Hook prompt".to_owned(),
            status: None,
            metadata: Vec::new(),
            blocks: item
                .get("fragments")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|fragment| string_field(fragment, "text"))
                .map(|text| ConversationBlock::new("markdown", None, text))
                .collect(),
        },
        "plan" => simple_text_item(item, id, kind, "activity", "Plan", "text"),
        "reasoning" => {
            let mut blocks = string_array_field(item, "summary")
                .into_iter()
                .map(|text| ConversationBlock::new("markdown", Some("Summary"), text))
                .collect::<Vec<_>>();
            blocks.extend(
                string_array_field(item, "content")
                    .into_iter()
                    .map(|text| ConversationBlock::new("markdown", Some("Details"), text)),
            );
            ConversationItem {
                id,
                kind,
                role: "activity".to_owned(),
                title: "Reasoning".to_owned(),
                status: None,
                metadata: Vec::new(),
                blocks,
            }
        }
        "commandExecution" => normalize_command(item, id, kind),
        "fileChange" => normalize_file_change(item, id, kind),
        "mcpToolCall" => normalize_mcp_call(item, id, kind),
        "dynamicToolCall" => normalize_dynamic_tool_call(item, id, kind),
        "collabAgentToolCall" => normalize_collab_call(item, id, kind),
        "subAgentActivity" => ConversationItem {
            id,
            kind,
            role: "activity".to_owned(),
            title: "Sub-agent activity".to_owned(),
            status: None,
            metadata: metadata_pairs([
                ("Kind", string_field(item, "kind")),
                ("Agent", string_field(item, "agentPath")),
                ("Thread", string_field(item, "agentThreadId")),
            ]),
            blocks: Vec::new(),
        },
        "webSearch" => {
            let mut blocks = text_block("markdown", Some("Query"), string_field(item, "query"));
            if let Some(results) = item.get("results").filter(|value| !value.is_null()) {
                blocks.push(ConversationBlock::new(
                    "json",
                    Some("Results"),
                    pretty_json(results),
                ));
            }
            ConversationItem {
                id,
                kind,
                role: "activity".to_owned(),
                title: "Web search".to_owned(),
                status: None,
                metadata: Vec::new(),
                blocks,
            }
        }
        "imageView" => attachment_item(item, id, kind, "Image viewed", "path"),
        "imageGeneration" => normalize_image_generation(item, id, kind),
        "sleep" => ConversationItem {
            id,
            kind,
            role: "activity".to_owned(),
            title: "Wait".to_owned(),
            status: None,
            metadata: metadata_if(
                "Duration",
                item.get("durationMs")
                    .and_then(Value::as_i64)
                    .map(format_duration),
            ),
            blocks: Vec::new(),
        },
        "enteredReviewMode" => {
            simple_text_item(item, id, kind, "system", "Entered review mode", "review")
        }
        "exitedReviewMode" => {
            simple_text_item(item, id, kind, "system", "Exited review mode", "review")
        }
        "contextCompaction" => ConversationItem {
            id,
            kind,
            role: "system".to_owned(),
            title: "Context compacted".to_owned(),
            status: None,
            metadata: Vec::new(),
            blocks: Vec::new(),
        },
        _ => ConversationItem {
            id,
            kind: kind.clone(),
            role: "activity".to_owned(),
            title: humanize_kind(&kind),
            status: string_field(item, "status"),
            metadata: Vec::new(),
            blocks: vec![ConversationBlock::new("json", None, pretty_json(item))],
        },
    }
}

fn normalize_user_content(content: Option<&Value>) -> Vec<ConversationBlock> {
    content
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|entry| {
            let kind = string_field(entry, "type").unwrap_or_else(|| "unknown".to_owned());
            match kind.as_str() {
                "text" => ConversationBlock::new(
                    "markdown",
                    None,
                    string_field(entry, "text").unwrap_or_default(),
                ),
                "image" => ConversationBlock::new(
                    "attachment",
                    Some("Image"),
                    string_field(entry, "url").unwrap_or_default(),
                ),
                "localImage" => ConversationBlock::new(
                    "attachment",
                    Some("Local image"),
                    string_field(entry, "path").unwrap_or_default(),
                ),
                "audio" => ConversationBlock::new(
                    "attachment",
                    Some("Audio"),
                    string_field(entry, "url").unwrap_or_default(),
                ),
                "localAudio" => ConversationBlock::new(
                    "attachment",
                    Some("Local audio"),
                    string_field(entry, "path").unwrap_or_default(),
                ),
                "skill" | "mention" => {
                    let label = string_field(entry, "name");
                    ConversationBlock::new(
                        "attachment",
                        label.as_deref(),
                        string_field(entry, "path").unwrap_or_default(),
                    )
                }
                _ => {
                    ConversationBlock::new("json", Some(&humanize_kind(&kind)), pretty_json(entry))
                }
            }
        })
        .collect()
}

fn normalize_command(item: &Value, id: Option<String>, kind: String) -> ConversationItem {
    let mut blocks = text_block("code", Some("Command"), string_field(item, "command"));
    blocks.extend(text_block(
        "output",
        Some("Output"),
        string_field(item, "aggregatedOutput"),
    ));
    ConversationItem {
        id,
        kind,
        role: "activity".to_owned(),
        title: "Command".to_owned(),
        status: string_field(item, "status"),
        metadata: metadata_pairs([
            ("Directory", string_field(item, "cwd")),
            (
                "Exit code",
                item.get("exitCode")
                    .and_then(Value::as_i64)
                    .map(|v| v.to_string()),
            ),
            (
                "Duration",
                item.get("durationMs")
                    .and_then(Value::as_i64)
                    .map(format_duration),
            ),
        ]),
        blocks,
    }
}

fn normalize_file_change(item: &Value, id: Option<String>, kind: String) -> ConversationItem {
    let blocks = item
        .get("changes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|change| {
            let path = string_field(change, "path").unwrap_or_else(|| "Unknown file".to_owned());
            let change_kind = string_field(change, "kind").unwrap_or_else(|| "update".to_owned());
            ConversationBlock::new(
                "diff",
                Some(&format!("{} · {path}", humanize_kind(&change_kind))),
                string_field(change, "diff").unwrap_or_default(),
            )
        })
        .collect();
    ConversationItem {
        id,
        kind,
        role: "activity".to_owned(),
        title: "File changes".to_owned(),
        status: string_field(item, "status"),
        metadata: Vec::new(),
        blocks,
    }
}

fn normalize_mcp_call(item: &Value, id: Option<String>, kind: String) -> ConversationItem {
    let server = string_field(item, "server").unwrap_or_else(|| "MCP".to_owned());
    let tool = string_field(item, "tool").unwrap_or_else(|| "tool".to_owned());
    let mut blocks = Vec::new();
    if let Some(arguments) = item.get("arguments") {
        blocks.push(ConversationBlock::new(
            "json",
            Some("Arguments"),
            pretty_json(arguments),
        ));
    }
    if let Some(result) = item.get("result").filter(|value| !value.is_null()) {
        blocks.push(ConversationBlock::new(
            "json",
            Some("Result"),
            pretty_json(result),
        ));
    }
    if let Some(error) = item
        .get("error")
        .and_then(|value| string_field(value, "message"))
    {
        blocks.push(ConversationBlock::new("output", Some("Error"), error));
    }
    ConversationItem {
        id,
        kind,
        role: "activity".to_owned(),
        title: format!("MCP · {server} / {tool}"),
        status: string_field(item, "status"),
        metadata: metadata_if(
            "Duration",
            item.get("durationMs")
                .and_then(Value::as_i64)
                .map(format_duration),
        ),
        blocks,
    }
}

fn normalize_dynamic_tool_call(item: &Value, id: Option<String>, kind: String) -> ConversationItem {
    let namespace = string_field(item, "namespace")
        .map(|value| format!("{value}."))
        .unwrap_or_default();
    let tool = string_field(item, "tool").unwrap_or_else(|| "tool".to_owned());
    let mut blocks = Vec::new();
    if let Some(arguments) = item.get("arguments") {
        blocks.push(ConversationBlock::new(
            "json",
            Some("Arguments"),
            pretty_json(arguments),
        ));
    }
    if let Some(output) = item.get("contentItems").filter(|value| !value.is_null()) {
        blocks.push(ConversationBlock::new(
            "json",
            Some("Result"),
            pretty_json(output),
        ));
    }
    ConversationItem {
        id,
        kind,
        role: "activity".to_owned(),
        title: format!("Tool · {namespace}{tool}"),
        status: string_field(item, "status"),
        metadata: metadata_if(
            "Duration",
            item.get("durationMs")
                .and_then(Value::as_i64)
                .map(format_duration),
        ),
        blocks,
    }
}

fn normalize_collab_call(item: &Value, id: Option<String>, kind: String) -> ConversationItem {
    let tool = string_field(item, "tool").unwrap_or_else(|| "agent action".to_owned());
    let mut blocks = text_block("markdown", Some("Prompt"), string_field(item, "prompt"));
    if let Some(states) = item.get("agentsStates") {
        blocks.push(ConversationBlock::new(
            "json",
            Some("Agents"),
            pretty_json(states),
        ));
    }
    ConversationItem {
        id,
        kind,
        role: "activity".to_owned(),
        title: format!("Agent · {}", humanize_kind(&tool)),
        status: string_field(item, "status"),
        metadata: metadata_pairs([
            ("Model", string_field(item, "model")),
            ("Reasoning", string_field(item, "reasoningEffort")),
        ]),
        blocks,
    }
}

fn normalize_image_generation(item: &Value, id: Option<String>, kind: String) -> ConversationItem {
    let mut blocks = text_block(
        "markdown",
        Some("Revised prompt"),
        string_field(item, "revisedPrompt"),
    );
    if let Some(path) = string_field(item, "savedPath") {
        blocks.push(ConversationBlock::new(
            "attachment",
            Some("Saved image"),
            path,
        ));
    }
    ConversationItem {
        id,
        kind,
        role: "activity".to_owned(),
        title: "Image generation".to_owned(),
        status: string_field(item, "status"),
        metadata: Vec::new(),
        blocks,
    }
}

fn attachment_item(
    item: &Value,
    id: Option<String>,
    kind: String,
    title: &str,
    field: &str,
) -> ConversationItem {
    ConversationItem {
        id,
        kind,
        role: "activity".to_owned(),
        title: title.to_owned(),
        status: string_field(item, "status"),
        metadata: Vec::new(),
        blocks: text_block("attachment", None, string_field(item, field)),
    }
}

fn simple_text_item(
    item: &Value,
    id: Option<String>,
    kind: String,
    role: &str,
    title: &str,
    field: &str,
) -> ConversationItem {
    ConversationItem {
        id,
        kind,
        role: role.to_owned(),
        title: title.to_owned(),
        status: string_field(item, "status"),
        metadata: Vec::new(),
        blocks: text_block("markdown", None, string_field(item, field)),
    }
}

impl ConversationBlock {
    fn new(kind: &str, label: Option<&str>, content: String) -> Self {
        Self {
            kind: kind.to_owned(),
            label: label.map(str::to_owned),
            content,
        }
    }
}

fn text_block(kind: &str, label: Option<&str>, content: Option<String>) -> Vec<ConversationBlock> {
    content
        .filter(|content| !content.is_empty())
        .map(|content| vec![ConversationBlock::new(kind, label, content)])
        .unwrap_or_default()
}

fn string_field(value: &Value, field: &str) -> Option<String> {
    value.get(field)?.as_str().map(str::to_owned)
}

fn string_array_field(value: &Value, field: &str) -> Vec<String> {
    value
        .get(field)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn metadata_if(label: &str, value: Option<String>) -> Vec<ConversationMetadata> {
    value
        .map(|value| {
            vec![ConversationMetadata {
                label: label.to_owned(),
                value,
            }]
        })
        .unwrap_or_default()
}

fn metadata_pairs<const N: usize>(pairs: [(&str, Option<String>); N]) -> Vec<ConversationMetadata> {
    pairs
        .into_iter()
        .filter_map(|(label, value)| {
            value.map(|value| ConversationMetadata {
                label: label.to_owned(),
                value,
            })
        })
        .collect()
}

fn pretty_json(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string())
}

fn humanize_kind(value: &str) -> String {
    let mut output = String::new();
    for (index, character) in value.chars().enumerate() {
        if index > 0 && character.is_uppercase() {
            output.push(' ');
        }
        if index == 0 {
            output.extend(character.to_uppercase());
        } else {
            output.extend(character.to_lowercase());
        }
    }
    output
}

fn format_duration(milliseconds: i64) -> String {
    if milliseconds < 1_000 {
        format!("{milliseconds} ms")
    } else {
        format!("{:.1} s", milliseconds as f64 / 1_000.0)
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

    #[test]
    fn keeps_only_dialogue_items_without_losing_primary_content() {
        let raw: RawThread = serde_json::from_value(serde_json::json!({
            "id": "thread-1",
            "turns": [{
                "id": "turn-1",
                "status": "completed",
                "startedAt": 1_700_000_000,
                "completedAt": 1_700_000_005,
                "durationMs": 5_000,
                "items": [
                    { "type": "userMessage", "id": "u1", "content": [
                        { "type": "text", "text": "Please inspect the project", "text_elements": [] },
                        { "type": "localImage", "path": "/tmp/reference.png" }
                    ]},
                    { "type": "agentMessage", "id": "a1", "text": "I found the issue.", "phase": "final_answer" },
                    { "type": "commandExecution", "id": "c1", "command": "cargo test", "cwd": "/workspace", "status": "completed", "aggregatedOutput": "7 passed", "exitCode": 0, "durationMs": 2500 },
                    { "type": "fileChange", "id": "f1", "status": "completed", "changes": [
                        { "path": "src/lib.rs", "kind": "update", "diff": "@@ -1 +1 @@" }
                    ]}
                ]
            }]
        }))
        .expect("full thread should decode");

        let conversation = SessionConversation::from_raw(raw);
        assert_eq!(conversation.item_count, 2);
        assert_eq!(conversation.turns[0].started_at, Some(1_700_000_000_000));
        assert_eq!(conversation.turns[0].items[0].role, "user");
        assert_eq!(
            conversation.turns[0].items[0].blocks[0].content,
            "Please inspect the project"
        );
        assert_eq!(conversation.turns[0].items[1].role, "assistant");
        assert!(conversation.turns[0]
            .items
            .iter()
            .all(|item| item.role == "user" || item.role == "assistant"));
    }
}
