# Changelog

All notable changes to SessionDeck are recorded here.

## 1.3.0 — 2026-08-12

Adds first-class creation of new Codex conversations from SessionDeck.

- Open a new-conversation dialog from the application header.
- Choose an existing local project with a native directory picker or enter its path directly.
- Create the underlying Codex thread with the selected project as its real working directory.
- Send the first message immediately, switch to the new Session, and stream its progress through the existing conversation view.
- Validate project directories before contacting Codex and keep approval handling enabled for the new thread.
- Verify the complete flow against the locally installed Codex App Server with a real disposable test conversation.

## 1.2.0 — 2026-08-12

Adds a focused conversation reader and the first in-app Codex messaging flow.

- Lazy-load persisted dialogue for the selected Codex session.
- Render user and Codex messages with safe Markdown and GitHub-flavored Markdown support.
- Show turns in their natural chronological order.
- Omit reasoning, commands, tool activity, and other implementation events from the reading view.
- Continue a session in the app through `thread/resume` and `turn/start`, then refresh until the answer completes.
- Handle App Server command, file, and permission approvals with allow-once, allow-for-session, and deny choices.
- Render blocking Codex questions separately from the conversation and return structured answers.
- Keep conversation payloads out of application logs and avoid executing raw HTML.
- Verify real local histories ranging from 8 to more than 1,100 persisted items.

## 1.1.0 — 2026-08-12

Adds a complete, read-only conversation reader.

- Lazy-load full persisted turns and items for the selected Codex session.
- Render user and Codex messages with safe Markdown and GitHub-flavored Markdown support.
- Keep conversation payloads out of application logs and avoid executing raw HTML.
- Verify real local histories ranging from 8 to more than 1,100 persisted items.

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
