import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import type { PendingInteraction } from "../types/session";
import { InteractionCard } from "./InteractionCard";

const commandApproval: PendingInteraction = {
  requestId: "n:7",
  threadId: "thread-1",
  turnId: "turn-1",
  kind: "command_approval",
  title: "Codex wants to run a command",
  reason: "Needs network access",
  command: "npm install react-markdown",
  cwd: "/workspace",
  details: [],
  availableActions: ["allow_once", "allow_session", "decline"],
  questions: [],
};

describe("InteractionCard", () => {
  it("shows the exact command, reason, scope, and approval choices", () => {
    const html = renderToStaticMarkup(
      <InteractionCard interaction={commandApproval} resolving={false} onResolve={vi.fn()} />,
    );
    expect(html).toContain("npm install react-markdown");
    expect(html).toContain("Needs network access");
    expect(html).toContain("/workspace");
    expect(html).toContain("Allow once");
    expect(html).toContain("Allow for session");
    expect(html).toContain("Deny");
  });
});
