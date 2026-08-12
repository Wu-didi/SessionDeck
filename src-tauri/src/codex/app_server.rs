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
use super::model::RawThread;

type RpcResult = Result<Value, CodexError>;
type PendingRequests = Arc<Mutex<HashMap<u64, Sender<RpcResult>>>>;

pub struct AppServerClient {
    child: Mutex<Child>,
    stdin: Mutex<ChildStdin>,
    pending: PendingRequests,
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

        let response_pending = Arc::clone(&pending);
        thread::spawn(move || read_responses(BufReader::new(stdout), response_pending));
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

    pub fn read_thread(&self, id: &str) -> Result<RawThread, CodexError> {
        let response = self.request(
            "thread/read",
            json!({ "threadId": id, "includeTurns": false }),
        )?;
        let response: ThreadReadResponse = serde_json::from_value(response)?;
        Ok(response.thread)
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

fn read_responses<R: BufRead>(reader: R, pending: PendingRequests) {
    for line in reader.lines() {
        let Ok(line) = line else { break };
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            eprintln!(
                "[SessionDeck] Ignored malformed App Server output ({} bytes)",
                line.len()
            );
            continue;
        };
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
