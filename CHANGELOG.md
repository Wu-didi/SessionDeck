# Changelog

All notable changes to SessionDeck are recorded here.

## 1.0.0 — 2026-08-12

First stable desktop release and the baseline for future development.

- Browse active and archived Codex CLI sessions through Codex App Server.
- Search sessions by name, ID, project, path, preview, and Git branch.
- Persist human-readable session names and verify the saved result.
- Group sessions by Git repository with a working-directory fallback.
- Pin sessions locally and archive or restore them through Codex.
- Resume the exact immutable session ID in its original working directory.
- Auto-detect common Linux terminals and provide a safely escaped fallback command.
- Discover Codex installed through PATH, NVM, or common npm locations.
- Ship native Debian, RPM, and AppImage packages.
