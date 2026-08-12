import type { CodexAdapter } from "../adapters/codex/CodexAdapter";
import type { CodexSession } from "../types/session";

export class SessionService {
  constructor(private readonly adapter: CodexAdapter) {}

  async list(): Promise<CodexSession[]> {
    const sessions = await this.adapter.listSessions();
    return [...sessions].sort((a, b) => (b.updatedAt ?? 0) - (a.updatedAt ?? 0));
  }

  async rename(id: string, name: string): Promise<CodexSession> {
    const trimmed = name.trim();
    if (!trimmed) throw new Error("Session name cannot be empty.");

    await this.adapter.renameSession(id, trimmed);
    const persisted = await this.adapter.getSession(id);
    if (!persisted || persisted.name !== trimmed) {
      throw new Error("Codex did not persist the new session name.");
    }
    return persisted;
  }
}
