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
RawThread → CodexSession mapper → project resolver
```

## Frontend

- `src/types` contains the normalized session contract.
- `src/adapters/codex` defines the adapter and its Tauri implementation.
- `src/services/session-service.ts` owns ordering and persistence verification.
- `src/features/sessions` contains pure search, formatting, and rename-state logic.
- `src/components` renders the developer-tool workspace.

React never reads Codex session files and never knows App Server response shapes.

## Rust backend

- `codex/app_server.rs` owns process lifecycle, request IDs, pending responses, timeouts, pagination, and protocol methods.
- `codex/manager.rs` reconnects after transport failures and exposes product operations.
- `codex/model.rs` maps raw threads into the stable UI model.
- `codex/project.rs` validates Git markers and derives project names.
- `terminal` contains safe command generation and Linux terminal detection.

The App Server process is a child of SessionDeck and is stopped when the application exits. Requests are serialized through a managed client. Server notifications are ignored by the MVP and their payloads are not logged.

## Data ownership

Codex remains authoritative for thread IDs, names, conversation history, timestamps, cwd, Git metadata, and archive state. SessionDeck currently owns only local pin state, stored as a set of IDs in WebView local storage.

## Failure behavior

- A missing Codex executable produces a dedicated runtime status.
- App Server startup and protocol errors reach the UI as visible retry states.
- Rename is not shown as successful until a follow-up `thread/read` confirms it.
- Terminal launch returns a structured fallback containing the safe manual command.
