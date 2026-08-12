import { describe, expect, it, vi } from "vitest";
import type { CodexAdapter } from "../adapters/codex/CodexAdapter";
import type { CodexSession } from "../types/session";
import { SessionService } from "./session-service";

function mockAdapter(overrides: Partial<CodexAdapter> = {}): CodexAdapter {
  return {
    listSessions: vi.fn().mockResolvedValue([]),
    getSession: vi.fn().mockResolvedValue(null),
    getConversation: vi.fn().mockResolvedValue(null),
    sendMessage: vi.fn(),
    createSession: vi.fn(),
    chooseProjectDirectory: vi.fn().mockResolvedValue(null),
    listInteractions: vi.fn().mockResolvedValue([]),
    resolveInteraction: vi.fn(),
    renameSession: vi.fn().mockResolvedValue(undefined),
    resumeSession: vi.fn(),
    archiveSession: vi.fn(),
    unarchiveSession: vi.fn(),
    setPinned: vi.fn(),
    getResumeCommand: vi.fn(),
    ...overrides,
  };
}

describe("SessionService", () => {
  it("sorts by updated time descending", async () => {
    const older: CodexSession = { id: "older", updatedAt: 10 };
    const newer: CodexSession = { id: "newer", updatedAt: 20 };
    const adapter = mockAdapter({ listSessions: vi.fn().mockResolvedValue([older, newer]) });
    await expect(new SessionService(adapter).list()).resolves.toEqual([newer, older]);
  });

  it("reloads the real thread and verifies rename persistence", async () => {
    const persisted: CodexSession = { id: "thread-1", name: "Progressive Noise" };
    const adapter = mockAdapter({ getSession: vi.fn().mockResolvedValue(persisted) });
    const result = await new SessionService(adapter).rename("thread-1", "  Progressive Noise  ");
    expect(adapter.renameSession).toHaveBeenCalledWith("thread-1", "Progressive Noise");
    expect(adapter.getSession).toHaveBeenCalledWith("thread-1");
    expect(result).toEqual(persisted);
  });

  it("reports a rename that Codex did not persist", async () => {
    const adapter = mockAdapter({ getSession: vi.fn().mockResolvedValue({ id: "thread-1", name: "Old" }) });
    await expect(new SessionService(adapter).rename("thread-1", "New")).rejects.toThrow("did not persist");
  });
});
