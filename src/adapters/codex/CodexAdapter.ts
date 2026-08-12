import type { CodexSession, CreatedSession, InteractionResolution, PendingInteraction, ResumeResult, SessionConversation, StartedTurn } from "../../types/session";

export interface CodexAdapter {
  listSessions(): Promise<CodexSession[]>;
  getSession(id: string): Promise<CodexSession | null>;
  getConversation(id: string): Promise<SessionConversation | null>;
  sendMessage(id: string, message: string): Promise<StartedTurn>;
  createSession(cwd: string, message: string): Promise<CreatedSession>;
  chooseProjectDirectory(initial?: string | null): Promise<string | null>;
  listInteractions(id: string): Promise<PendingInteraction[]>;
  resolveInteraction(requestId: string, resolution: InteractionResolution): Promise<void>;
  renameSession(id: string, name: string): Promise<void>;
  resumeSession(session: CodexSession): Promise<ResumeResult>;
  archiveSession(id: string): Promise<void>;
  unarchiveSession(id: string): Promise<void>;
  setPinned(id: string, pinned: boolean): Promise<void>;
  getResumeCommand(session: CodexSession): Promise<string>;
}
