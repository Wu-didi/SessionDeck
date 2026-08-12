import { describe, expect, it } from "vitest";
import type { CodexSession } from "../../types/session";
import { matchesSession, searchSessions } from "./search";

const session: CodexSession = {
  id: "019c-ABC-123",
  name: "Progressive Noise",
  projectName: "pi05",
  cwd: "/home/user/workspace/pi05/src/model",
  preview: "Modify correlated Gaussian noise for the action chunk",
  git: { branch: "exp/progressive-noise" },
};

describe("session search", () => {
  it.each(["progressive", "NOISE", "019c-abc", "pi05", "workspace/pi05", "gaussian", "exp/prog"])(
    "matches a partial, case-insensitive query: %s",
    (query) => expect(matchesSession(session, query)).toBe(true),
  );

  it("does not treat a preview as the explicit name", () => {
    const unnamed = { ...session, name: null };
    expect(unnamed.name).toBeNull();
    expect(matchesSession(unnamed, "gaussian")).toBe(true);
  });

  it("filters across all sessions", () => {
    const other = { ...session, id: "other", name: "RobotWin Evaluation", projectName: "robotwin" };
    expect(searchSessions([session, other], "robotwin")).toEqual([other]);
  });
});
