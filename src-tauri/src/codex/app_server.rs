use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};

use super::cli::configure_external_command;
use super::error::CodexError;
use super::model::{
    ConversationMetadata, CreatedSession, InteractionOption, InteractionQuestion,
    PendingInteraction, RawThread, StartedTurn,
};

type RpcResult = Result<Value, CodexError>;
type PendingRequests = Arc<Mutex<HashMap<u64, Sender<RpcResult>>>>;
type PendingServerRequests = Arc<Mutex<HashMap<String, StoredServerRequest>>>;

#[derive(Clone)]
struct StoredServerRequest {
    id: Value,
    method: String,
    params: Value,
    interaction: PendingInteraction,
}

pub struct AppServerClient {
    child: Mutex<Child>,
    stdin: Mutex<ChildStdin>,
    pending: PendingRequests,
    server_requests: PendingServerRequests,
    next_id: AtomicU64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ThreadListResponse {
    data: Vec<RawThread>,
    next_cursor: Option<String>,
}

#[derive(Deserialize)]
struct ThreadReadResponse {
    thread: RawThread,
}

#[derive(Deserialize)]
struct ThreadStartResponse {
    thread: StartedThreadResponse,
}

#[derive(Deserialize)]
struct StartedThreadResponse {
    id: String,
}

#[derive(Deserialize)]
struct TurnStartResponse {
    turn: StartedTurnResponse,
}

#[derive(Deserialize)]
struct StartedTurnResponse {
    id: String,
    status: String,
}

impl AppServerClient {
    pub fn start(executable: PathBuf) -> Result<Self, CodexError> {
        eprintln!("[SessionDeck] Starting Codex App Server");
        let mut command = Command::new(&executable);
        command
            .args(["app-server", "--stdio"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        configure_external_command(&mut command, &executable);
        let mut child = command
            .spawn()
            .map_err(|error| CodexError::Start(error.to_string()))?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| CodexError::Start("stdin was unavailable".into()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| CodexError::Start("stdout was unavailable".into()))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| CodexError::Start("stderr was unavailable".into()))?;
        let pending = Arc::new(Mutex::new(HashMap::new()));
        let server_requests = Arc::new(Mutex::new(HashMap::new()));

        let response_pending = Arc::clone(&pending);
        let response_server_requests = Arc::clone(&server_requests);
        thread::spawn(move || {
            read_responses(
                BufReader::new(stdout),
                response_pending,
                response_server_requests,
            )
        });
        thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                // Drain stderr without recording potentially sensitive text.
                eprintln!(
                    "[SessionDeck] Codex App Server diagnostic ({} bytes)",
                    line.len()
                );
            }
        });

        let client = Self {
            child: Mutex::new(child),
            stdin: Mutex::new(stdin),
            pending,
            server_requests,
            next_id: AtomicU64::new(1),
        };
        client.initialize()?;
        eprintln!("[SessionDeck] Codex App Server connected");
        Ok(client)
    }

    fn initialize(&self) -> Result<(), CodexError> {
        self.request(
            "initialize",
            json!({
                "clientInfo": {
                    "name": "sessiondeck",
                    "title": "SessionDeck",
                    "version": env!("CARGO_PKG_VERSION")
                },
                "capabilities": {
                    "experimentalApi": false,
                    "requestAttestation": false
                }
            }),
        )?;
        self.notify("initialized", None)
    }

    pub fn list_threads(&self, archived: bool) -> Result<Vec<RawThread>, CodexError> {
        let mut sessions = Vec::new();
        let mut cursor: Option<String> = None;

        loop {
            let response = self.request(
                "thread/list",
                json!({
                    "cursor": cursor,
                    "limit": 100,
                    "sortKey": "updated_at",
                    "sortDirection": "desc",
                    "archived": archived
                }),
            )?;
            let page: ThreadListResponse = serde_json::from_value(response)?;
            sessions.extend(page.data);
            cursor = page.next_cursor;
            if cursor.is_none() || sessions.len() >= 5_000 {
                break;
            }
        }
        Ok(sessions)
    }

    pub fn read_thread(&self, id: &str, include_turns: bool) -> Result<RawThread, CodexError> {
        let response = self.request(
            "thread/read",
            json!({ "threadId": id, "includeTurns": include_turns }),
        )?;
        let response: ThreadReadResponse = serde_json::from_value(response)?;
        Ok(response.thread)
    }

    pub fn start_turn(
        &self,
        thread_id: &str,
        message: &str,
        client_user_message_id: &str,
    ) -> Result<StartedTurn, CodexError> {
        self.request(
            "thread/resume",
            json!({
                "threadId": thread_id,
                "approvalPolicy": "on-request"
            }),
        )?;
        self.start_turn_request(thread_id, message, client_user_message_id)
    }

    pub fn create_thread(
        &self,
        cwd: &str,
        message: &str,
        client_user_message_id: &str,
    ) -> Result<CreatedSession, CodexError> {
        let response = self.request(
            "thread/start",
            json!({
                "cwd": cwd,
                "approvalPolicy": "on-request"
            }),
        )?;
        let response: ThreadStartResponse = serde_json::from_value(response)?;
        let started =
            self.start_turn_request(&response.thread.id, message, client_user_message_id)?;
        Ok(CreatedSession {
            session_id: response.thread.id,
            turn_id: started.turn_id,
            status: started.status,
        })
    }

    fn start_turn_request(
        &self,
        thread_id: &str,
        message: &str,
        client_user_message_id: &str,
    ) -> Result<StartedTurn, CodexError> {
        let response = self.request(
            "turn/start",
            json!({
                "threadId": thread_id,
                "clientUserMessageId": client_user_message_id,
                "input": [{
                    "type": "text",
                    "text": message,
                    "text_elements": []
                }],
                "approvalPolicy": "on-request"
            }),
        )?;
        let response: TurnStartResponse = serde_json::from_value(response)?;
        Ok(StartedTurn {
            turn_id: response.turn.id,
            status: response.turn.status,
        })
    }

    pub fn pending_interactions(
        &self,
        thread_id: &str,
    ) -> Result<Vec<PendingInteraction>, CodexError> {
        let requests = self
            .server_requests
            .lock()
            .map_err(|_| CodexError::Protocol("server request lock was poisoned".into()))?;
        let mut interactions = requests
            .values()
            .filter(|request| request.interaction.thread_id == thread_id)
            .map(|request| request.interaction.clone())
            .collect::<Vec<_>>();
        interactions.sort_by_key(|interaction| interaction.started_at_ms.unwrap_or(i64::MAX));
        Ok(interactions)
    }

    pub fn resolve_interaction(
        &self,
        request_id: &str,
        action: &str,
        answers: &HashMap<String, Vec<String>>,
        form_data: Option<Value>,
    ) -> Result<(), CodexError> {
        let request = self
            .server_requests
            .lock()
            .map_err(|_| CodexError::Protocol("server request lock was poisoned".into()))?
            .get(request_id)
            .cloned()
            .ok_or_else(|| CodexError::Protocol("interaction is no longer pending".into()))?;
        let result = interaction_response(&request, action, answers, form_data)?;
        self.write_message(&json!({ "id": request.id, "result": result }))?;
        if let Ok(mut requests) = self.server_requests.lock() {
            requests.remove(request_id);
        }
        Ok(())
    }

    pub fn rename_thread(&self, id: &str, name: &str) -> Result<(), CodexError> {
        self.request("thread/name/set", json!({ "threadId": id, "name": name }))?;
        Ok(())
    }

    pub fn archive_thread(&self, id: &str) -> Result<(), CodexError> {
        self.request("thread/archive", json!({ "threadId": id }))?;
        Ok(())
    }

    pub fn unarchive_thread(&self, id: &str) -> Result<(), CodexError> {
        self.request("thread/unarchive", json!({ "threadId": id }))?;
        Ok(())
    }

    fn request(&self, method: &str, params: Value) -> Result<Value, CodexError> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (sender, receiver) = mpsc::channel();
        self.pending
            .lock()
            .map_err(|_| CodexError::Protocol("pending request lock was poisoned".into()))?
            .insert(id, sender);

        let payload = json!({ "method": method, "id": id, "params": params });
        if let Err(error) = self.write_message(&payload) {
            if let Ok(mut pending) = self.pending.lock() {
                pending.remove(&id);
            }
            return Err(error);
        }
        receive_response(receiver, &self.pending, id)
    }

    fn notify(&self, method: &str, params: Option<Value>) -> Result<(), CodexError> {
        let payload = match params {
            Some(params) => json!({ "method": method, "params": params }),
            None => json!({ "method": method }),
        };
        self.write_message(&payload)
    }

    fn write_message(&self, value: &Value) -> Result<(), CodexError> {
        let mut bytes = serde_json::to_vec(value)?;
        bytes.push(b'\n');
        let mut stdin = self
            .stdin
            .lock()
            .map_err(|_| CodexError::Protocol("stdin lock was poisoned".into()))?;
        stdin.write_all(&bytes)?;
        stdin.flush()?;
        Ok(())
    }
}

fn receive_response(
    receiver: Receiver<RpcResult>,
    pending: &PendingRequests,
    id: u64,
) -> RpcResult {
    match receiver.recv_timeout(Duration::from_secs(20)) {
        Ok(response) => response,
        Err(mpsc::RecvTimeoutError::Timeout) => {
            if let Ok(mut requests) = pending.lock() {
                requests.remove(&id);
            }
            Err(CodexError::Timeout)
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => Err(CodexError::ConnectionClosed),
    }
}

fn read_responses<R: BufRead>(
    reader: R,
    pending: PendingRequests,
    server_requests: PendingServerRequests,
) {
    for line in reader.lines() {
        let Ok(line) = line else { break };
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            eprintln!(
                "[SessionDeck] Ignored malformed App Server output ({} bytes)",
                line.len()
            );
            continue;
        };
        if let Some(method) = value.get("method").and_then(Value::as_str) {
            if let Some(id) = value.get("id") {
                if let Some(request) = normalize_server_request(id.clone(), method, &value) {
                    eprintln!(
                        "[SessionDeck] Interaction requested for session {} ({})",
                        request.interaction.thread_id, request.interaction.kind
                    );
                    if let Ok(mut requests) = server_requests.lock() {
                        requests.insert(request.interaction.request_id.clone(), request);
                    }
                }
            } else if method == "serverRequest/resolved" {
                if let Some(id) = value
                    .get("params")
                    .and_then(|params| params.get("requestId"))
                {
                    let key = request_key(id);
                    if let Ok(mut requests) = server_requests.lock() {
                        requests.remove(&key);
                    }
                }
            }
            continue;
        }
        let Some(id) = value.get("id").and_then(request_id) else {
            // Notifications are deliberately not logged because their payloads may contain content.
            continue;
        };
        let Some(sender) = pending
            .lock()
            .ok()
            .and_then(|mut requests| requests.remove(&id))
        else {
            continue;
        };
        let result = if let Some(error) = value.get("error") {
            let message = error
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("unknown RPC error");
            Err(CodexError::Rpc(message.to_owned()))
        } else if let Some(result) = value.get("result") {
            Ok(result.clone())
        } else {
            Err(CodexError::Protocol(
                "response contained neither result nor error".into(),
            ))
        };
        let _ = sender.send(result);
    }

    if let Ok(mut requests) = pending.lock() {
        for (_, sender) in requests.drain() {
            let _ = sender.send(Err(CodexError::ConnectionClosed));
        }
    }
}

fn normalize_server_request(
    id: Value,
    method: &str,
    envelope: &Value,
) -> Option<StoredServerRequest> {
    let params = envelope.get("params")?.clone();
    let request_id = request_key(&id);
    let thread_id =
        string_value(&params, "threadId").or_else(|| string_value(&params, "conversationId"))?;
    let turn_id = string_value(&params, "turnId");
    let reason = string_value(&params, "reason");
    let cwd = string_value(&params, "cwd");
    let started_at_ms = params.get("startedAtMs").and_then(Value::as_i64);
    let mut details = Vec::new();
    let mut questions = Vec::new();

    let (kind, title, command, available_actions) = match method {
        "item/commandExecution/requestApproval" => (
            "command_approval",
            "Codex wants to run a command",
            string_value(&params, "command"),
            approval_actions(&params),
        ),
        "item/fileChange/requestApproval" => {
            push_detail(
                &mut details,
                "Write access",
                string_value(&params, "grantRoot"),
            );
            (
                "file_approval",
                "Codex wants to modify files",
                None,
                vec![
                    "allow_once".into(),
                    "allow_session".into(),
                    "decline".into(),
                ],
            )
        }
        "item/permissions/requestApproval" => {
            if let Some(permissions) = params.get("permissions") {
                push_detail(
                    &mut details,
                    "Requested permissions",
                    serde_json::to_string_pretty(permissions).ok(),
                );
            }
            (
                "permission_approval",
                "Codex requests additional permissions",
                None,
                vec![
                    "allow_once".into(),
                    "allow_session".into(),
                    "decline".into(),
                ],
            )
        }
        "execCommandApproval" => {
            let command = params
                .get("command")
                .and_then(Value::as_array)
                .map(|parts| {
                    parts
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(" ")
                });
            (
                "command_approval",
                "Codex wants to run a command",
                command,
                vec![
                    "allow_once".into(),
                    "allow_session".into(),
                    "decline".into(),
                ],
            )
        }
        "applyPatchApproval" => {
            if let Some(changes) = params.get("fileChanges").and_then(Value::as_object) {
                push_detail(
                    &mut details,
                    "Files",
                    Some(changes.keys().cloned().collect::<Vec<_>>().join("\n")),
                );
            }
            (
                "file_approval",
                "Codex wants to modify files",
                None,
                vec![
                    "allow_once".into(),
                    "allow_session".into(),
                    "decline".into(),
                ],
            )
        }
        "item/tool/requestUserInput" => {
            questions = normalize_questions(&params);
            (
                "user_input",
                "Codex needs your input",
                None,
                vec!["submit".into(), "cancel".into()],
            )
        }
        "mcpServer/elicitation/request" => {
            push_detail(&mut details, "Server", string_value(&params, "serverName"));
            push_detail(&mut details, "URL", string_value(&params, "url"));
            if let Some(schema) = params.get("requestedSchema") {
                push_detail(
                    &mut details,
                    "Requested form",
                    serde_json::to_string_pretty(schema).ok(),
                );
            }
            (
                "mcp_approval",
                "An MCP server requests confirmation",
                None,
                vec!["allow_once".into(), "decline".into()],
            )
        }
        _ => return None,
    };

    let interaction = PendingInteraction {
        request_id,
        thread_id,
        turn_id,
        kind: kind.into(),
        title: title.into(),
        reason: reason.or_else(|| string_value(&params, "message")),
        command,
        cwd,
        details,
        available_actions,
        questions,
        started_at_ms,
    };
    Some(StoredServerRequest {
        id,
        method: method.into(),
        params,
        interaction,
    })
}

fn interaction_response(
    request: &StoredServerRequest,
    action: &str,
    answers: &HashMap<String, Vec<String>>,
    form_data: Option<Value>,
) -> Result<Value, CodexError> {
    if !request
        .interaction
        .available_actions
        .iter()
        .any(|available| available == action)
    {
        return Err(CodexError::Protocol("invalid interaction action".into()));
    }
    match request.method.as_str() {
        "item/commandExecution/requestApproval" | "item/fileChange/requestApproval" => Ok(json!({
            "decision": match action {
                "allow_once" => "accept",
                "allow_session" => "acceptForSession",
                "decline" => "decline",
                "cancel" => "cancel",
                _ => return Err(CodexError::Protocol("invalid approval action".into())),
            }
        })),
        "execCommandApproval" | "applyPatchApproval" => Ok(json!({
            "decision": match action {
                "allow_once" => Value::String("approved".into()),
                "allow_session" => Value::String("approved_for_session".into()),
                "decline" => json!({ "denied": { "rejection": "Declined in SessionDeck" } }),
                "cancel" => Value::String("abort".into()),
                _ => return Err(CodexError::Protocol("invalid approval action".into())),
            }
        })),
        "item/permissions/requestApproval" => {
            let permissions = if action == "decline" {
                json!({})
            } else {
                granted_permissions(request.params.get("permissions"))
            };
            Ok(json!({
                "permissions": permissions,
                "scope": if action == "allow_session" { "session" } else { "turn" }
            }))
        }
        "item/tool/requestUserInput" => {
            if action == "cancel" {
                return Ok(json!({ "answers": {} }));
            }
            let mapped = answers
                .iter()
                .map(|(id, values)| (id.clone(), json!({ "answers": values })))
                .collect::<serde_json::Map<_, _>>();
            Ok(json!({ "answers": mapped }))
        }
        "mcpServer/elicitation/request" => Ok(json!({
            "action": if action == "allow_once" { "accept" } else { "decline" },
            "content": if action == "allow_once" { form_data } else { None },
            "_meta": null
        })),
        _ => Err(CodexError::Protocol("unsupported interaction type".into())),
    }
}

fn request_key(id: &Value) -> String {
    match id {
        Value::String(value) => format!("s:{value}"),
        Value::Number(value) => format!("n:{value}"),
        other => format!("j:{other}"),
    }
}

fn string_value(value: &Value, field: &str) -> Option<String> {
    value.get(field)?.as_str().map(str::to_owned)
}

fn push_detail(details: &mut Vec<ConversationMetadata>, label: &str, value: Option<String>) {
    if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
        details.push(ConversationMetadata {
            label: label.into(),
            value,
        });
    }
}

fn approval_actions(params: &Value) -> Vec<String> {
    let available = params.get("availableDecisions").and_then(Value::as_array);
    let supports = |decision: &str| {
        available.is_none_or(|values| values.iter().any(|value| value.as_str() == Some(decision)))
    };
    let mut actions = Vec::new();
    if supports("accept") {
        actions.push("allow_once".into());
    }
    if supports("acceptForSession") {
        actions.push("allow_session".into());
    }
    if supports("decline") {
        actions.push("decline".into());
    }
    actions
}

fn normalize_questions(params: &Value) -> Vec<InteractionQuestion> {
    params
        .get("questions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|question| {
            Some(InteractionQuestion {
                id: string_value(question, "id")?,
                header: string_value(question, "header").unwrap_or_default(),
                question: string_value(question, "question")?,
                is_secret: question
                    .get("isSecret")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                options: question
                    .get("options")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|option| {
                        Some(InteractionOption {
                            label: string_value(option, "label")?,
                            description: string_value(option, "description").unwrap_or_default(),
                        })
                    })
                    .collect(),
            })
        })
        .collect()
}

fn granted_permissions(requested: Option<&Value>) -> Value {
    let mut granted = serde_json::Map::new();
    if let Some(requested) = requested.and_then(Value::as_object) {
        for field in ["network", "fileSystem"] {
            if let Some(value) = requested.get(field).filter(|value| !value.is_null()) {
                granted.insert(field.into(), value.clone());
            }
        }
    }
    Value::Object(granted)
}

fn request_id(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| value.as_str()?.parse().ok())
}

impl Drop for AppServerClient {
    fn drop(&mut self) {
        if let Ok(mut child) = self.child.lock() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_command_approval_and_maps_session_decision() {
        let envelope = json!({
            "id": 42,
            "method": "item/commandExecution/requestApproval",
            "params": {
                "threadId": "thread-1",
                "turnId": "turn-1",
                "itemId": "item-1",
                "startedAtMs": 1700000000000_i64,
                "reason": "Needs network access",
                "command": "npm install react-markdown",
                "cwd": "/workspace",
                "availableDecisions": ["accept", "acceptForSession", "decline"]
            }
        });
        let request = normalize_server_request(
            json!(42),
            "item/commandExecution/requestApproval",
            &envelope,
        )
        .expect("command approval should normalize");
        assert_eq!(request.interaction.request_id, "n:42");
        assert_eq!(request.interaction.thread_id, "thread-1");
        assert_eq!(
            request.interaction.command.as_deref(),
            Some("npm install react-markdown")
        );
        assert_eq!(
            interaction_response(&request, "allow_session", &HashMap::new(), None)
                .expect("decision should map"),
            json!({ "decision": "acceptForSession" })
        );
    }

    #[test]
    fn maps_permission_grants_without_nullable_fields_and_supports_denial() {
        let envelope = json!({
            "id": "permission-1",
            "method": "item/permissions/requestApproval",
            "params": {
                "threadId": "thread-1",
                "turnId": "turn-1",
                "itemId": "item-1",
                "startedAtMs": 1700000000000_i64,
                "cwd": "/workspace",
                "reason": "Write generated files",
                "permissions": {
                    "network": null,
                    "fileSystem": { "write": ["/workspace/output"] }
                }
            }
        });
        let request = normalize_server_request(
            json!("permission-1"),
            "item/permissions/requestApproval",
            &envelope,
        )
        .expect("permission approval should normalize");
        let accepted = interaction_response(&request, "allow_once", &HashMap::new(), None)
            .expect("permission should map");
        assert_eq!(accepted["scope"], "turn");
        assert!(accepted["permissions"].get("network").is_none());
        assert!(accepted["permissions"].get("fileSystem").is_some());

        let declined = interaction_response(&request, "decline", &HashMap::new(), None)
            .expect("denial should map");
        assert_eq!(declined, json!({ "permissions": {}, "scope": "turn" }));
    }

    #[test]
    fn maps_structured_user_answers() {
        let envelope = json!({
            "id": 9,
            "method": "item/tool/requestUserInput",
            "params": {
                "threadId": "thread-1",
                "turnId": "turn-1",
                "itemId": "item-1",
                "isBlocking": true,
                "questions": [{
                    "id": "scope",
                    "header": "Scope",
                    "question": "How long should this apply?",
                    "isOther": false,
                    "isSecret": false,
                    "options": [{ "label": "Once", "description": "This turn only" }]
                }]
            }
        });
        let request = normalize_server_request(json!(9), "item/tool/requestUserInput", &envelope)
            .expect("question should normalize");
        assert_eq!(request.interaction.questions[0].id, "scope");
        let answers = HashMap::from([("scope".into(), vec!["Once".into()])]);
        assert_eq!(
            interaction_response(&request, "submit", &answers, None).expect("answer should map"),
            json!({ "answers": { "scope": { "answers": ["Once"] } } })
        );
    }
}
