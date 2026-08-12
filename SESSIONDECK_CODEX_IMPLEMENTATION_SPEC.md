# SessionDeck — Codex CLI Session Manager
## Implementation Specification for Codex

> **Core principle:** Name it. Find it. Resume it.

---

## 1. Project Goal

Build a local-first desktop application for managing Codex CLI sessions.

The problem is simple:

I frequently open many terminals and run Codex in different repositories or for different tasks.

After many sessions accumulate, `codex resume` becomes difficult to use because I can no longer tell which session corresponds to which previous task.

The product must solve this problem first:

1. Show existing Codex sessions clearly.
2. Let the user rename a session with a human-readable name.
3. Let the user search and identify the correct session.
4. Let the user resume exactly that session.
5. Show which project / working directory the session belongs to.

This is **not** another AI IDE.

It is a **visual session manager for Codex CLI**.

---

# 2. Product Definition

Working name:

**SessionDeck**

Tagline:

> **Never lose a Codex session again.**

Core message:

> **Name it. Find it. Resume it.**

SessionDeck should sit between the user and Codex history:

```text
Codex CLI
   ↓
Codex Sessions
   ↓
SessionDeck
   ↓
Name / Search / Project / Preview
   ↓
Resume exact session
```

---

# 3. Real User Scenario

Typical usage:

```text
Terminal 1
repo: pi05
codex
task: debug inference

Terminal 2
repo: pi05
codex
task: implement progressive noise

Terminal 3
repo: robotwin
codex
task: evaluation scripts

Terminal 4
repo: realtime-vla
codex
task: deployment bug
```

A few days later:

```bash
codex resume
```

The user sees many sessions but cannot confidently identify the correct one.

The desired workflow is:

```text
Open SessionDeck
      ↓
Select project
      ↓
Search / inspect sessions
      ↓
See human-readable session name
      ↓
Confirm cwd / branch / preview / time
      ↓
Resume
      ↓
Continue exact previous Codex conversation
```

---

# 4. MVP Scope

The first usable version must only focus on the following vertical slice:

```text
Discover sessions
      ↓
Display sessions
      ↓
Inspect session
      ↓
Rename session
      ↓
Search session
      ↓
Resume exact session
```

Do not expand scope before this works reliably.

---

# 5. Required Technology Stack

Use:

- Tauri
- React
- TypeScript
- Rust

Optional:

- Tailwind CSS
- Zustand only if state management becomes necessary

Avoid unnecessary dependencies.

The app must be local-first.

---

# 6. Architecture Principle

Do not couple React UI directly to Codex internal APIs.

Use an adapter architecture.

Recommended structure:

```text
React UI
   ↓
SessionService
   ↓
CodexAdapter
   ↓
AppServerCodexAdapter
```

Define an abstraction similar to:

```ts
export interface CodexAdapter {
  listSessions(): Promise<CodexSession[]>;
  getSession(id: string): Promise<CodexSession | null>;
  renameSession(id: string, name: string): Promise<void>;
  resumeSession(id: string): Promise<void>;
  archiveSession?(id: string): Promise<void>;
  unarchiveSession?(id: string): Promise<void>;
  setPinned?(id: string, pinned: boolean): Promise<void>;
}
```

Future adapters may include:

```text
AppServerCodexAdapter
CliCodexAdapter
LocalHistoryAdapter
```

Do not hard-code App Server implementation inside UI components.

---

# 7. Verify the Real Codex Environment First

Before implementing Codex integration, inspect the actual local Codex installation.

Check:

```bash
codex --version
codex --help
codex resume --help
codex app-server --help
```

Then verify the current official Codex App Server schema.

Specifically verify whether the installed version supports:

```text
thread/list
thread/read
thread/name/set
thread/resume
thread/archive
thread/unarchive
thread/delete
thread/metadata/update
```

Do not assume API request or response schemas from memory.

Build against the actual installed version.

If current Codex behavior differs from documentation:

1. Prefer compatibility with the installed version.
2. Isolate compatibility code in the Codex adapter layer.
3. Document the discrepancy.

---

# 8. Session Data Model

Create an internal normalized model.

Example:

```ts
export type CodexSession = {
  id: string;

  name?: string | null;
  preview?: string | null;

  cwd?: string | null;

  createdAt?: number | null;
  updatedAt?: number | null;

  git?: {
    branch?: string | null;
    sha?: string | null;
    originUrl?: string | null;
  } | null;

  pinned?: boolean;
  archived?: boolean;

  projectName?: string | null;
};
```

Do not expose raw Codex API responses directly to the UI.

Use:

```text
Raw Codex Response
        ↓
Mapper
        ↓
CodexSession
        ↓
UI
```

---

# 9. Core Feature 1 — Session Discovery

On application startup:

1. Detect Codex CLI.
2. Start or connect to Codex App Server.
3. Load existing sessions.
4. Normalize them into `CodexSession`.
5. Display them.

Default sort:

```text
updatedAt DESC
```

The UI must handle at least 100 sessions without becoming difficult to use.

---

# 10. Core Feature 2 — Session List

The session list must show enough information to identify a session without opening it.

Each row/card should display:

```text
Session Name
Project
Updated Time
Preview
Git Branch (if available)
```

Example:

```text
★ Progressive Noise
  pi05 · exp/progressive-noise
  Updated 20 min ago

  "Modify correlated Gaussian noise for the action chunk..."
```

If a session has no explicit name:

Do not pretend the preview is the real name.

Use a fallback title visually marked as inferred.

Example:

```text
Untitled Session
"Help me modify Gaussian noise..."
```

---

# 11. Core Feature 3 — Session Details

Selecting a session opens a details panel.

Display:

```text
Name
Session ID
Project
CWD
Created At
Updated At
Git Branch
Git SHA
Git Origin
Preview
Pinned
Archived
```

Session ID must be shown in full and copyable.

This is important.

The original problem includes difficulty finding the correct resume identifier.

---

# 12. Core Feature 4 — Rename Session

This is one of the most important features in the product.

The user must be able to assign a human-readable name such as:

```text
Progressive Noise
K-Trajectory WTA
Inference Async Bug
RobotWin Evaluation
```

Rename behavior:

```text
Select session
      ↓
Rename
      ↓
Enter new name
      ↓
Save
      ↓
Update real Codex thread name
      ↓
Reload session
      ↓
Confirm new name persisted
```

Prefer the official Codex operation:

```text
thread/name/set
```

Do not implement rename as a SessionDeck-only alias if the installed Codex version supports real thread names.

Internally:

```text
session.id
```

must remain the primary identifier.

Never use the session name as the primary key.

Duplicate names are allowed.

Example UX:

```text
Progressive Noise   ✎
```

Click or press F2:

```text
[ Progressive Noise                ]
```

Keyboard:

```text
Enter → Save
Esc   → Cancel
```

After rename succeeds, reload the session list and verify persistence.

If rename fails:

```text
Failed to rename session.
Retry
```

Do not optimistically show a permanent rename if Codex did not actually persist it.

---

# 13. Core Feature 5 — Search

Provide a global search field.

Shortcut:

```text
Ctrl/Cmd + K
```

MVP search fields:

```text
session name
session id
project
cwd
preview
git branch
```

Search must be:

- case-insensitive
- immediate
- tolerant of partial strings

Example:

```text
query: noise
```

Possible results:

```text
Progressive Noise
pi05

Noise Initialization Debug
robotwin
```

Search should work across all projects by default.

---

# 14. Core Feature 6 — Project Grouping

Sessions must be grouped or filterable by project.

Project resolution strategy:

## Preferred

Find Git repository root from the session cwd.

Example:

```text
/home/user/workspace/pi05/src/model
```

should resolve to:

```text
pi05
```

## Fallback

If no Git repository exists:

```text
projectName = basename(cwd)
```

Examples:

```text
All Projects
pi05
robotwin
realtime-vla
libero
```

The first MVP can use a project filter instead of a complex project tree.

---

# 15. Core Feature 7 — Resume

The user must be able to continue the exact previous Codex conversation.

Button:

```text
▶ Resume
```

Required behavior:

```text
Get session ID
      ↓
Get original cwd
      ↓
Launch terminal
      ↓
cd original cwd
      ↓
codex resume <SESSION_ID>
```

Always resume internally by session ID.

Do not rely on the human-readable name.

Example command:

```bash
cd "/home/user/workspace/pi05" && codex resume "019c..."
```

If the current Codex App Server offers a better official resume mechanism, it may be used internally, but the expected user experience remains:

> clicking Resume continues exactly the selected session.

---

# 16. Terminal Launcher Abstraction

Do not scatter terminal-specific shell logic around the codebase.

Create an abstraction.

Example:

```rust
pub trait TerminalLauncher {
    fn launch(
        &self,
        cwd: &str,
        command: &str,
    ) -> Result<(), TerminalLaunchError>;
}
```

First target the current Linux development environment.

Later support:

```text
GNOME Terminal
Konsole
Kitty
WezTerm
Alacritty
iTerm2
Terminal.app
Windows Terminal
Custom command
```

For MVP, auto-detect common Linux terminals.

If terminal launch fails:

show:

```text
Unable to launch a terminal.

Resume command:

cd "/path/to/project" && codex resume "SESSION_ID"
```

and provide a button:

```text
Copy Command
```

---

# 17. Core Feature 8 — Copy Resume Command

Every session detail page should provide:

```text
Copy Resume Command
```

Generated command:

```bash
cd "/original/cwd" && codex resume "SESSION_ID"
```

Use safe argument escaping.

Do not construct unsafe shell commands with naive string concatenation.

---

# 18. P0 Supporting Features

After the main vertical slice works, implement:

## Pin

Important sessions can be pinned.

Prefer Codex native pinned metadata if supported.

## Archive

Support:

```text
Archive
Unarchive
```

Prefer official Codex APIs.

Do not make Delete a prominent action in the first UI.

---

# 19. UI Layout

Use a modern developer-tool layout.

Recommended three-column layout:

```text
┌──────────────────────────────────────────────────────────────────────┐
│ SessionDeck                                      Search sessions ⌘K │
├────────────────┬──────────────────────────┬──────────────────────────┤
│ Projects       │ Sessions                 │ Session Details          │
│                │                          │                          │
│ All        42  │ ★ Progressive Noise      │ Progressive Noise        │
│ Starred     5  │   pi05                  │                          │
│                │   updated 20m            │ ID                       │
│ pi05       12  │                          │ 019c...                   │
│ robotwin    8  │   K-Trajectory WTA       │                          │
│ realtime    9  │   pi05                  │ Path                     │
│                │   yesterday              │ ~/workspace/pi05         │
│ Archived       │                          │                          │
│                │   Async inference bug    │ Branch                   │
│                │   realtime-vla           │ exp/progressive-noise    │
│                │                          │                          │
│                │                          │ Preview                  │
│                │                          │ "Modify Gaussian..."      │
│                │                          │                          │
│                │                          │ [Rename] [Resume]        │
└────────────────┴──────────────────────────┴──────────────────────────┘
```

For an initial implementation, a two-column layout is acceptable:

```text
Session List | Session Details
```

Do not spend excessive time polishing visuals before the core workflow works.

---

# 20. Visual Style

The application should look like a professional developer tool.

Requirements:

- clean
- restrained
- dense enough for many sessions
- native desktop feeling
- dark and light system theme support
- keyboard-friendly
- minimal animation

Avoid:

- cartoon styling
- huge cards
- oversized whitespace
- gradients everywhere
- glassmorphism
- unnecessary animation
- dashboard-style decoration

Prioritize information density and usability.

---

# 21. Keyboard Interaction

MVP keyboard behavior:

```text
Ctrl/Cmd + K → Search

↑ / ↓        → Move session selection

Enter        → Open/select session

F2           → Rename selected session

Esc          → Cancel rename / clear temporary UI state
```

A future version may support:

```text
Ctrl/Cmd + Enter → Resume
```

Do not block MVP on advanced keyboard features.

---

# 22. Error Handling

The app must not silently fail.

## Codex CLI not installed

Display:

```text
Codex CLI was not found.

Install Codex CLI or configure its executable path.
```

## App Server unavailable

Display:

```text
Unable to connect to Codex App Server.

Session management features may be limited.
```

Do not crash the app.

## Session list failure

Display retry UI.

## Rename failure

Do not fake success.

## Resume failure

Show the exact resume command so the user can run it manually.

## Missing cwd

Allow resume without `cd` if Codex supports it, otherwise clearly warn the user.

---

# 23. Logging

Implement useful application logs.

Log:

```text
Application startup
Codex executable detection
Codex version
App Server startup/connect
Session count
Session refresh
Rename operation
Resume operation
Terminal detection
Errors
```

Do not write full conversation contents into ordinary logs.

Do not log secrets or credentials.

---

# 24. Local-first and Privacy Requirements

Default behavior:

```text
No cloud backend
No SessionDeck account
No telemetry by default
No conversation upload
No analytics SDK required
```

SessionDeck should read only the data required to provide session management.

Codex remains the owner of Codex conversation history.

---

# 25. Data Ownership

Architectural rule:

> Codex owns conversations. SessionDeck owns organization.

Codex should remain authoritative for:

```text
thread id
thread name
conversation
created time
updated time
cwd
git metadata
pinned state
archived state
```

SessionDeck may later own local metadata such as:

```text
project aliases
tags
notes
UI preferences
terminal preferences
cached search index
```

Do not duplicate full conversations into a new authoritative database.

---

# 26. Future Local Database

Do not build a complex database before needed.

When local metadata becomes necessary, use SQLite.

Potential future tables:

```text
session_metadata
project_alias
tags
session_tags
settings
```

Do not store the complete Codex conversation as the main source of truth.

---

# 27. Suggested Repository Structure

Use a clear modular structure.

Example:

```text
sessiondeck/
│
├── src/
│   ├── components/
│   ├── features/
│   │   ├── sessions/
│   │   ├── projects/
│   │   ├── search/
│   │   ├── rename/
│   │   └── resume/
│   │
│   ├── services/
│   │   ├── session-service.ts
│   │   └── project-service.ts
│   │
│   ├── adapters/
│   │   └── codex/
│   │
│   └── types/
│
├── src-tauri/
│   └── src/
│       ├── codex/
│       │   ├── mod.rs
│       │   ├── app_server.rs
│       │   ├── cli.rs
│       │   └── mapper.rs
│       │
│       ├── terminal/
│       │   ├── mod.rs
│       │   └── linux.rs
│       │
│       └── main.rs
│
├── docs/
│   ├── architecture.md
│   └── codex-integration.md
│
├── README.md
├── CONTRIBUTING.md
└── LICENSE
```

Adjust structure when justified, but preserve separation of concerns.

---

# 28. Code Quality Requirements

Use:

- TypeScript strict mode
- clear Rust error types
- modular React components
- clear service/adaptor separation

Do not:

- put Codex JSON-RPC code in React components
- put terminal launching logic in UI components
- use session names as IDs
- modify Codex session files directly unless implementing a documented fallback
- use unsafe shell command construction
- swallow errors
- create giant components or giant Rust modules

---

# 29. Tests

At minimum add tests for:

```text
Codex raw response → CodexSession mapping

Session search filtering

Project resolution from cwd

Git root → project name resolution

Resume command generation

Shell argument escaping

Rename state handling
```

If App Server integration is difficult to test directly, create mocked adapter tests.

---

# 30. README Requirements

Create a useful README from the beginning.

First screen:

```markdown
# SessionDeck

**Never lose a Codex session again.**

SessionDeck is a local-first visual session manager for Codex CLI.

Name your sessions.
Find the right conversation.
Resume instantly.

> Name it. Find it. Resume it.
```

Core features:

```text
- Browse Codex sessions
- Rename sessions
- Group sessions by project
- Search history
- Inspect cwd / Git branch / session ID
- Resume the exact conversation
```

Also state:

> SessionDeck does not replace Codex. It makes Codex CLI history usable.

---

# 31. Open-source Requirements

Prepare the repository so it can later become a serious public project.

Include:

```text
README.md
LICENSE
CONTRIBUTING.md
.gitignore
basic issue templates if convenient
architecture documentation
```

Use MIT or Apache-2.0 unless there is a reason to choose otherwise.

Do not delay MVP functionality for community infrastructure.

---

# 32. Explicitly Out of Scope for This Iteration

Do NOT implement yet:

```text
AI-generated conversation summaries
Tags
Notes
Fork visualization
Session relationship graphs
Statistics dashboards
Cloud sync
Accounts
Team collaboration
Multi-user features
Code editor
Git client
Embedded AI chat
Terminal emulator
Plugin marketplace
Agent marketplace
```

These are future features.

---

# 33. MVP Acceptance Tests

The first implementation is complete only when all of the following work.

## Test A — Existing sessions are visible

Open SessionDeck.

Existing Codex sessions appear.

---

## Test B — Session can be identified

Selecting a session shows:

```text
Session ID
CWD
Updated time
Preview
Git branch when available
```

---

## Test C — Real rename works

Rename a session:

```text
Before:
Help modify noise...

After:
Progressive Noise
```

Restart SessionDeck.

The new name remains.

Reload the session through Codex.

The Codex thread itself contains the updated name.

A SessionDeck-only alias is not sufficient when real Codex rename is supported.

---

## Test D — Correct resume works

Click:

```text
Resume
```

The app must continue the exact selected Codex conversation.

It must not:

```text
create a new thread
resume another thread
resume the newest thread accidentally
```

---

## Test E — Multiple projects are distinguishable

Sessions from:

```text
repo A
repo B
repo C
```

must display their correct project context.

---

## Test F — Search works

Searching:

```text
progressive
```

must find a session named:

```text
Progressive Noise
```

Searching a branch, cwd fragment, ID fragment, or preview text should also work.

---

## Test G — App Server failure is survivable

If App Server cannot start:

The application does not crash.

It displays a meaningful error.

If possible, provide CLI/manual fallback.

---

# 34. Development Order

Implement in this order.

## Phase 1 — Environment inspection

Verify Codex installation and real APIs.

Do not write speculative API code before this.

---

## Phase 2 — Project bootstrap

Create Tauri + React + TypeScript application.

Confirm desktop app launches.

---

## Phase 3 — Codex adapter

Create normalized session model and adapter abstraction.

Implement session listing.

---

## Phase 4 — Session UI

Display real sessions.

Add details panel.

---

## Phase 5 — Rename

Implement persistent real Codex thread rename.

This is a critical milestone.

---

## Phase 6 — Resume

Implement exact session resume.

This is the second critical milestone.

---

## Phase 7 — Search and project filtering

Implement basic local filtering.

---

## Phase 8 — Pin / archive / copy command

Only after core flow works.

---

## Phase 9 — Tests and documentation

Run:

```text
typecheck
lint
tests
Rust checks
Tauri build/dev
```

Fix obvious issues.

---

# 35. Critical Milestone

The project is considered viable once this exact workflow works:

```text
Open SessionDeck

       ↓

See my real Codex sessions

       ↓

Select one

       ↓

Rename it to:
"Progressive Noise"

       ↓

Restart the app

       ↓

Still see:
"Progressive Noise"

       ↓

Click Resume

       ↓

Continue the exact original conversation
```

Do not move to advanced features until this flow is reliable.

---

# 36. Final Deliverables for This Iteration

After implementation, provide:

1. Current repository tree
2. Exact commands to install dependencies
3. Exact command to run development mode
4. Exact command to build
5. Codex CLI version detected
6. Codex APIs actually used
7. Explanation of how session listing works
8. Explanation of how rename works
9. Explanation of how resume works
10. Current terminal support
11. Known limitations
12. Test results
13. Screenshots if convenient
14. The three most valuable next features

Do not automatically implement the next features after reporting.

Stop after the MVP vertical slice is complete and working.

---

# 37. Final Product Principle

Do not lose sight of the actual problem.

The product is not:

> a GUI wrapper around JSON files.

The product is not:

> another Codex IDE.

The product is:

> **a persistent human-readable workspace for Codex CLI sessions.**

The first version only needs to do three things exceptionally well:

# Name it.

Give a Codex session a meaningful human-readable identity.

# Find it.

Make old sessions easy to recognize by project, search, preview, time, path, and Git context.

# Resume it.

Continue the exact previous Codex conversation immediately.

> **Name it. Find it. Resume it.**
