import type { CodexSession, ResumeResult } from "../../types/session";

export interface CodexAdapter {
  listSessions(): Promise<CodexSession[]>;
  getSession(id: string): Promise<CodexSession | null>;
  renameSession(id: string, name: string): Promise<void>;
  resumeSession(session: CodexSession): Promise<ResumeResult>;
  archiveSession(id: string): Promise<void>;
  unarchiveSession(id: string): Promise<void>;
  setPinned(id: string, pinned: boolean): Promise<void>;
  getResumeCommand(session: CodexSession): Promise<string>;
}
