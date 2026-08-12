# Contributing to SessionDeck

Thanks for helping make Codex CLI history easier to use.

## Development setup

1. Install the requirements listed in the README.
2. Run `npm install`.
3. Run `npm run tauri:dev`.

Before submitting a change, run:

```bash
npm run typecheck
npm test
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --all --check
cargo test --manifest-path src-tauri/Cargo.toml
```

Keep protocol-specific code behind `CodexAdapter` and `AppServerClient`. Do not read or modify Codex history files directly, use a session name as an identifier, log conversation content, or add network services without an explicit product decision.

Bug reports should include the operating system, Codex CLI version, terminal, relevant SessionDeck error, and reproduction steps. Remove session content and credentials before posting logs.
