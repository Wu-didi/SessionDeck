import { invoke } from "@tauri-apps/api/core";
import type { CodexSession, ResumeResult, RuntimeStatus } from "../../types/session";
import type { CodexAdapter } from "./CodexAdapter";
import { readPinnedIds, writePinnedIds } from "./pin-store";

function withPins(sessions: CodexSession[]): CodexSession[] {
  const pinnedIds = readPinnedIds();
  return sessions.map((session) => ({ ...session, pinned: pinnedIds.has(session.id) }));
}

export class AppServerCodexAdapter implements CodexAdapter {
  async runtimeStatus(): Promise<RuntimeStatus> {
    return invoke<RuntimeStatus>("runtime_status");
  }

  async listSessions(): Promise<CodexSession[]> {
    return withPins(await invoke<CodexSession[]>("list_sessions"));
  }

  async getSession(id: string): Promise<CodexSession | null> {
    const session = await invoke<CodexSession | null>("get_session", { id });
    if (!session) return null;
    return { ...session, pinned: readPinnedIds().has(id) };
  }

  async renameSession(id: string, name: string): Promise<void> {
    await invoke("rename_session", { id, name });
  }

  async resumeSession(session: CodexSession): Promise<ResumeResult> {
    return invoke<ResumeResult>("resume_session", {
      id: session.id,
      cwd: session.cwd ?? null,
    });
  }

  async archiveSession(id: string): Promise<void> {
    await invoke("archive_session", { id });
  }

  async unarchiveSession(id: string): Promise<void> {
    await invoke("unarchive_session", { id });
  }

  async setPinned(id: string, pinned: boolean): Promise<void> {
    const ids = readPinnedIds();
    if (pinned) ids.add(id);
    else ids.delete(id);
    writePinnedIds(ids);
  }

  async getResumeCommand(session: CodexSession): Promise<string> {
    return invoke<string>("get_resume_command", {
      id: session.id,
      cwd: session.cwd ?? null,
    });
  }
}
