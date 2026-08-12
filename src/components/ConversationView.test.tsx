import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import type { SessionConversation } from "../types/session";
import { ConversationView } from "./ConversationView";

const conversation: SessionConversation = {
  sessionId: "thread-1",
  itemCount: 5,
  turns: [{
    id: "turn-1",
    status: "completed",
    startedAt: 1_700_000_000_000,
    durationMs: 2_500,
    items: [
      {
        id: "user-1",
        kind: "userMessage",
        role: "user",
        title: "You",
        metadata: [],
        blocks: [{ kind: "markdown", content: "Inspect **this** <script>alert(1)</script>" }],
      },
      {
        id: "agent-1",
        kind: "agentMessage",
        role: "assistant",
        title: "Codex",
        metadata: [],
        blocks: [{ kind: "markdown", content: "Older answer." }],
      },
      {
        id: "command-1",
        kind: "commandExecution",
        role: "activity",
        title: "Command",
        status: "completed",
        metadata: [{ label: "Directory", value: "/workspace" }],
        blocks: [{ kind: "code", label: "Command", content: "cargo test" }],
      },
    ],
  }, {
    id: "turn-2",
    status: "completed",
    items: [
      {
        id: "user-2",
        kind: "userMessage",
        role: "user",
        title: "You",
        metadata: [],
        blocks: [{ kind: "markdown", content: "Newest question" }],
      },
      {
        id: "agent-2",
        kind: "agentMessage",
        role: "assistant",
        title: "Codex",
        metadata: [],
        blocks: [{ kind: "markdown", content: "Newest answer." }],
      },
    ],
  }],
};

describe("ConversationView", () => {
  it("renders dialogue chronologically, hides activity, and escapes raw HTML", () => {
    const html = renderToStaticMarkup(
      <ConversationView
        conversation={conversation}
        loading={false}
        onRetry={vi.fn()}
        onSend={vi.fn()}
        sending={false}
        interactions={[]}
        interactionErrors={{}}
        onResolveInteraction={vi.fn()}
      />,
    );
    expect(html).toContain("Inspect <strong>this</strong>");
    expect(html).toContain("Older answer.");
    expect(html).not.toContain("cargo test");
    expect(html).not.toContain("<details");
    expect(html).not.toContain("<script>");
    expect(html).toContain("&lt;script&gt;");
    expect(html.indexOf("Inspect <strong>this</strong>")).toBeLessThan(html.indexOf("Newest question"));
    expect(html).toContain("Chronological");
    expect(html).toContain("Continue this Codex session");
  });

  it("renders a retry state with the App Server error", () => {
    const html = renderToStaticMarkup(
      <ConversationView
        loading={false}
        error="Thread not found"
        onRetry={vi.fn()}
        onSend={vi.fn()}
        sending={false}
        interactions={[]}
        interactionErrors={{}}
        onResolveInteraction={vi.fn()}
      />,
    );
    expect(html).toContain("Conversation could not be loaded");
    expect(html).toContain("Thread not found");
    expect(html).toContain("Retry");
  });
});
