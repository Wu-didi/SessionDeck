# Architecture

SessionDeck follows a small adapter-based architecture:

```text
React components
      ↓
SessionService
      ↓
CodexAdapter
      ↓
Tauri invoke boundary
      ↓
CodexManager → AppServerClient → codex app-server --stdio
      ↓
RawThread → CodexSession / SessionConversation mapper → project resolver
```

## Frontend

- `src/types` contains normalized session and conversation contracts.
- `src/adapters/codex` defines the adapter and its Tauri implementation.
- `src/services/session-service.ts` owns ordering and persistence verification.
- `src/features/sessions` contains pure search, formatting, and rename-state logic.
- `src/components` renders the developer-tool workspace and safe Markdown conversation reader.

React never reads Codex session files and never knows App Server response shapes.

## Rust backend

- `codex/app_server.rs` owns process lifecycle, request IDs, pending responses, timeouts, pagination, and protocol methods.
- `codex/manager.rs` reconnects after transport failures and exposes product operations.
- `codex/model.rs` maps raw threads and user/assistant dialogue into stable UI models.
- `codex/project.rs` validates Git markers and derives project names.
- `terminal` contains safe command generation and Linux terminal detection.

The App Server process is a child of SessionDeck and is stopped when the application exits. Requests are serialized through a managed client. Conversation history is loaded only for the selected session and cached in memory for that application run. In-app messages start a turn, then the frontend polls the normalized thread until that turn reaches a terminal status. Server-initiated approval and user-input requests are held in a separate per-thread queue; the UI responds using the original JSON-RPC request ID. Conversation content is not logged.

## Data ownership

Codex remains authoritative for thread IDs, names, conversation history, timestamps, cwd, Git metadata, and archive state. SessionDeck currently owns only local pin state, stored as a set of IDs in WebView local storage.

## Failure behavior

- A missing Codex executable produces a dedicated runtime status.
- App Server startup and protocol errors reach the UI as visible retry states.
- Rename is not shown as successful until a follow-up `thread/read` confirms it.
- Conversation loading and in-app message refresh have independent error states and do not block session management.
- Approval requests remain pending until the user explicitly allows or denies them; transport failures keep the card visible for retry.
- Terminal launch returns a structured fallback containing the safe manual command.
