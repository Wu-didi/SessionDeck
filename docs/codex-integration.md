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
| `thread/read` | Read a thread and verify persisted rename state |
| `thread/name/set` | Store the real human-readable Codex thread name |
| `thread/archive` | Archive a thread |
| `thread/unarchive` | Restore an archived thread |

The installed schema also supports `thread/resume`, `thread/delete`, and `thread/metadata/update`. SessionDeck deliberately does not call `thread/delete`. `thread/metadata/update` only patches Git metadata in this version and therefore cannot store pins.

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

## Resume

Although `thread/resume` exists, it loads a thread into App Server rather than providing the requested interactive terminal experience. SessionDeck therefore launches:

```bash
cd -- '<captured cwd>' && codex resume -- '<immutable session id>'
```

Terminal processes receive command arguments directly rather than an interpolated shell string. The displayed manual command uses POSIX single-quote escaping.

## Local verification result

The read-only probe on the development machine successfully loaded 151 active sessions. All 151 included cwd, preview, and timestamps; 115 included a Git branch; 2 already had explicit Codex names. No session was renamed, resumed, or archived during this probe.

## Compatibility notes

The CLI still labels App Server experimental. All protocol-specific code is isolated in `AppServerClient`, so a future schema change does not require React component changes. Before upgrading the minimum Codex version, regenerate both schema and TypeScript bindings and compare the six methods above.

Desktop launchers may omit shell-managed paths such as NVM. SessionDeck checks `CODEX_PATH`, inherited `PATH`, common system/user npm locations, and `~/.nvm/versions/node/*/bin`. It prepends the resolved executable directory when starting both App Server and a resume terminal so the Codex Node launcher can find its matching `node` binary.
