# Codex integration

## Verified environment

The implementation was developed and verified against:

```text
codex-cli 0.147.0
```

The authoritative request and response fields were generated locally with:

```bash
codex app-server generate-json-schema --out /tmp/sessiondeck-schema
codex app-server generate-ts --out /tmp/sessiondeck-types
```

The stable schema for this installed version includes all methods used by SessionDeck.

## Methods used

| Method | Use |
| --- | --- |
| `initialize` / `initialized` | Start the protocol connection |
| `thread/list` | Page through active and archived threads |
| `thread/read` | Read metadata, verify names, and load complete persisted turns/items |
| `thread/resume` | Load the selected persisted thread into App Server for in-app messaging |
| `turn/start` | Append a text message and start a Codex response turn |
| `thread/name/set` | Store the real human-readable Codex thread name |
| `thread/archive` | Archive a thread |
| `thread/unarchive` | Restore an archived thread |

The installed schema also supports `thread/delete` and `thread/metadata/update`. SessionDeck deliberately does not call `thread/delete`. `thread/metadata/update` only patches Git metadata in this version and therefore cannot store pins.

## Listing

SessionDeck requests pages of 100 with:

```json
{
  "sortKey": "updated_at",
  "sortDirection": "desc",
  "archived": false
}
```

It follows `nextCursor`, repeats the request for archived threads, maps raw fields, converts second timestamps to JavaScript milliseconds, and applies a defensive 5,000-thread limit.

## Rename

The backend sends:

```json
{
  "method": "thread/name/set",
  "params": {
    "threadId": "<immutable id>",
    "name": "<trimmed human-readable name>"
  }
}
```

It then calls `thread/read` with `includeTurns: false`. The command succeeds only if the returned `thread.name` exactly matches the requested value. The UI does not permanently apply an optimistic rename.

## Conversation history

When a session is selected, SessionDeck lazily sends:

```json
{
  "method": "thread/read",
  "params": {
    "threadId": "<immutable id>",
    "includeTurns": true
  }
}
```

Turns and items are normalized in Rust before crossing the Tauri boundary. Only user and agent messages are retained for the reading view; reasoning, commands, outputs, diffs, tool calls, searches, and other implementation activity are omitted. Turns remain in their natural chronological order. Raw HTML in Markdown is not executed.

## In-app conversation

Sending a message first calls `thread/resume`, then calls `turn/start` with a text input and a unique `clientUserMessageId`. Both requests use `approvalPolicy: "on-request"`. SessionDeck does not request the experimental `excludeTurns` optimization, so this flow works with its non-experimental client capability declaration. After the turn is accepted, the UI reloads the conversation and checks the per-thread interaction queue until the turn status changes from `inProgress`.

App Server approvals are server-initiated JSON-RPC requests, not notifications. SessionDeck retains the request ID, method, and private response-routing data in Rust while exposing a normalized card to React. It supports command execution, file modification, requested permission profiles, legacy command/patch approvals, blocking `request_user_input` questions, and basic MCP confirmation. An approval response is sent with the original request ID only after the user chooses an action.

## Resume

For a fully interactive Codex terminal, SessionDeck still launches:

```bash
cd -- '<captured cwd>' && codex resume -- '<immutable session id>'
```

Terminal processes receive command arguments directly rather than an interpolated shell string. The displayed manual command uses POSIX single-quote escaping.

## Local verification result

The read-only probe on the development machine successfully loaded 152 sessions. A direct integration test loaded the newest session's complete turn/item history, and GUI tests covered histories containing 8, 96, 465, and 1,118 persisted items. No session was renamed, resumed, or archived during these probes.

## Compatibility notes

The CLI still labels App Server experimental. All protocol-specific code is isolated in `AppServerClient`, so a future schema change does not require React component changes. Before upgrading the minimum Codex version, regenerate both schema and TypeScript bindings and compare the methods above.

Desktop launchers may omit shell-managed paths such as NVM. SessionDeck checks `CODEX_PATH`, inherited `PATH`, common system/user npm locations, and `~/.nvm/versions/node/*/bin`. It prepends the resolved executable directory when starting both App Server and a resume terminal so the Codex Node launcher can find its matching `node` binary.
