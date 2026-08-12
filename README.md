# SessionDeck

**Never lose a Codex session again.**

SessionDeck is a local-first visual session manager for Codex CLI.

Current stable release: **1.3.0**

Name your sessions.<br>
Find the right conversation.<br>
Continue it instantly.

> **Name it. Find it. Continue it.**

SessionDeck does not replace Codex. It makes Codex CLI history usable.

## Core features

- Browse real Codex sessions through Codex App Server
- Read user/Codex dialogue in chronological order with safe Markdown rendering
- Lazy-load conversation history only when a session is selected
- Continue an existing Codex session directly inside SessionDeck
- Create a new Codex session in a chosen local project and send its first message
- Persist human-readable names with `thread/name/set`
- Group sessions by their Git repository or working-directory fallback
- Search names, IDs, projects, paths, previews, and Git branches
- Inspect the complete session ID, cwd, timestamps, and Git context
- Resume the exact conversation in the original cwd
- Copy a safely escaped manual resume command
- Pin locally and archive through Codex
- Use keyboard shortcuts: `Ctrl/Cmd+K`, arrows, `F2`, and `Esc`

## Requirements

- Codex CLI with App Server support (developed against `codex-cli 0.147.0`)
- Zenity or KDialog for the native project-directory picker
- Node.js 18 or newer
- Rust stable
- Linux desktop libraries required by Tauri

On Ubuntu/Debian, install the Tauri prerequisites:

```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev libdbus-1-dev pkg-config
```

Install Rust with the official [rustup instructions](https://rustup.rs/) if `cargo` is not already available.

SessionDeck first checks `CODEX_PATH`, then `PATH`, common system/user npm locations, and installed NVM Node versions. This lets a desktop-launched app find Codex even when it does not inherit the interactive shell environment. Set `CODEX_PATH` to the full Codex executable path for a custom installation.

## Install and run

```bash
npm install
npm run tauri:dev
```

Build the desktop package:

```bash
npm run tauri:build
```

The build helper caches the AppImage type-2 runtime under the user cache directory so subsequent builds do not depend on downloading it again.

Build only the web frontend:

```bash
npm run build
```

## Tests

```bash
npm run typecheck
npm test
cargo test --manifest-path src-tauri/Cargo.toml
```

If the Tauri system libraries are not installed, the platform-independent Rust core can still be tested:

```bash
cargo test --manifest-path src-tauri/Cargo.toml --no-default-features --lib
```

Run the read-only local Codex integration probe:

```bash
node scripts/verify-codex-app-server.mjs
```

The probe reports only field coverage and abbreviated IDs. It does not print conversation text or mutate sessions.

## How it works

The React UI talks to a `CodexAdapter`, not to Codex internals. The Tauri backend starts `codex app-server --stdio`, completes the initialization handshake, and exchanges newline-delimited protocol messages. Raw threads are normalized before they reach React.

Session listing requests active and archived threads in pages of 100, sorts by `updated_at`, and resolves each project from a valid Git root. Rename writes the real Codex thread name, reads the thread again, and fails visibly if the new name was not persisted. In-app messages resume the exact thread through App Server. When Codex requests a command, file change, extra permission, or user input, SessionDeck pauses the turn and shows the request before responding.

See [Architecture](docs/architecture.md) and [Codex integration](docs/codex-integration.md) for implementation details.

## Terminal support

The Linux launcher currently auto-detects:

- GNOME Terminal
- Konsole
- Kitty
- WezTerm
- Alacritty
- `x-terminal-emulator`

If launch fails, SessionDeck shows and copies the exact manual resume command.

## Privacy

- No cloud backend
- No SessionDeck account
- No telemetry or analytics SDK
- No conversation upload
- No direct edits to Codex history files
- No full conversation content in normal application logs

## Current limitations

- Desktop launch currently targets Linux.
- Pin state is SessionDeck-local because Codex `0.147.0` has no native pinned field.
- The Codex App Server command is still labeled experimental by the CLI.
- In-app approval supports allow-once, allow-for-session, deny, and structured Codex questions. Specialized MCP forms may still require the terminal workflow.
- SessionDeck caps a single refresh at 5,000 threads as a defensive limit.
- macOS and Windows terminal launchers are not implemented yet.

## License

[MIT](LICENSE)
