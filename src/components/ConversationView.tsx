import { useEffect, useMemo, useRef, useState } from "react";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import type { ConversationBlock, ConversationItem, ConversationTurn, InteractionResolution, PendingInteraction, SessionConversation } from "../types/session";
import { InteractionCard } from "./InteractionCard";

type ConversationViewProps = {
  conversation?: SessionConversation;
  loading: boolean;
  error?: string | null;
  onRetry: () => void;
  onSend: (message: string) => Promise<void>;
  sending: boolean;
  sendError?: string | null;
  interactions: PendingInteraction[];
  resolvingInteractionId?: string | null;
  interactionErrors: Record<string, string>;
  onResolveInteraction: (interaction: PendingInteraction, resolution: InteractionResolution) => Promise<void>;
};

type DialogueTurn = {
  turn: ConversationTurn;
  sequence: number;
};

function Block({ block }: { block: ConversationBlock }) {
  if (block.kind === "markdown") {
    return (
      <div className="conversation-markdown">
        {block.label && <div className="block-label">{block.label}</div>}
        <ReactMarkdown
          remarkPlugins={[remarkGfm]}
          components={{
            a: ({ href, children }) => <a href={href} target="_blank" rel="noreferrer">{children}</a>,
          }}
        >
          {block.content}
        </ReactMarkdown>
      </div>
    );
  }

  if (block.kind === "attachment") {
    return (
      <div className="conversation-attachment">
        <span>{block.label || "Attachment"}</span>
        <code title={block.content}>{block.content || "Unavailable"}</code>
      </div>
    );
  }

  return (
    <div className={`conversation-code ${block.kind}`}>
      {block.label && <div className="block-label">{block.label}</div>}
      <pre><code>{block.content}</code></pre>
    </div>
  );
}

function ConversationMessage({ item }: { item: ConversationItem }) {
  return (
    <article className={`conversation-message ${item.role}`} data-item-kind={item.kind}>
      <header><span className="message-avatar">{item.role === "user" ? "Y" : "C"}</span><strong>{item.title}</strong></header>
      {item.blocks.length > 0 && (
        <div className="conversation-blocks">
          {item.blocks.map((block, index) => <Block key={`${item.id || item.kind}-${index}`} block={block} />)}
        </div>
      )}
    </article>
  );
}

function TurnView({ turn, sequence, latest }: DialogueTurn & { latest: boolean }) {
  return (
    <section className="conversation-turn" aria-label={`Turn ${sequence}`}>
      <div className="turn-divider"><span>{latest ? "Latest turn" : `Turn ${sequence}`}</span></div>
      <div className="turn-items">
        {turn.items.map((item, itemIndex) => (
          <ConversationMessage key={item.id || `${turn.id}-${itemIndex}`} item={item} />
        ))}
      </div>
    </section>
  );
}

function ChatComposer({
  sessionId,
  onSend,
  sending,
  error,
}: {
  sessionId: string;
  onSend: (message: string) => Promise<void>;
  sending: boolean;
  error?: string | null;
}) {
  const [draft, setDraft] = useState("");
  const submittingRef = useRef(false);
  useEffect(() => setDraft(""), [sessionId]);

  const submit = async () => {
    const message = draft.trim();
    if (!message || sending || submittingRef.current) return;
    submittingRef.current = true;
    try {
      await onSend(message);
      setDraft("");
    } catch {
      // The parent renders the actionable App Server error and keeps the draft intact.
    } finally {
      submittingRef.current = false;
    }
  };

  return (
    <div className="conversation-composer">
      <textarea
        value={draft}
        disabled={sending}
        rows={2}
        placeholder="Continue this Codex session…"
        aria-label="Message Codex"
        onChange={(event) => setDraft(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
            event.preventDefault();
            void submit();
          }
        }}
      />
      <div className="composer-actions">
        <span>{sending ? "Codex is responding…" : "Enter to send · Shift+Enter for a new line"}</span>
        <button className="button primary compact" disabled={sending || !draft.trim()} onClick={() => void submit()}>
          {sending ? "Working…" : "Send"}
        </button>
      </div>
      {error && <p className="composer-error">{error}</p>}
    </div>
  );
}

export function ConversationView({
  conversation,
  loading,
  error,
  onRetry,
  onSend,
  sending,
  sendError,
  interactions,
  resolvingInteractionId,
  interactionErrors,
  onResolveInteraction,
}: ConversationViewProps) {
  const dialogueTurns = useMemo<DialogueTurn[]>(() => {
    if (!conversation) return [];
    return conversation.turns
      .map((turn, index) => ({
        turn: {
          ...turn,
          items: turn.items.filter((item) => item.role === "user" || item.role === "assistant"),
        },
        sequence: index + 1,
      }))
      .filter(({ turn }) => turn.items.length > 0);
  }, [conversation]);

  if (loading) {
    return (
      <div className="conversation-state" role="status">
        <span className="conversation-spinner" />
        <strong>Loading conversation…</strong>
        <p>Reading persisted dialogue from Codex. Nothing is modified.</p>
      </div>
    );
  }

  if (error) {
    return (
      <div className="conversation-state error-state">
        <strong>Conversation could not be loaded</strong>
        <p>{error}</p>
        <button className="button" onClick={onRetry}>Retry</button>
      </div>
    );
  }

  if (!conversation) return null;

  const messageCount = dialogueTurns.reduce((total, { turn }) => total + turn.items.length, 0);
  return (
    <div className="conversation-reader">
      <ChatComposer
        sessionId={conversation.sessionId}
        onSend={onSend}
        sending={sending}
        error={sendError}
      />
      {interactions.length > 0 && (
        <div className="interaction-stack">
          {interactions.map((interaction) => (
            <InteractionCard
              key={interaction.requestId}
              interaction={interaction}
              resolving={resolvingInteractionId === interaction.requestId}
              error={interactionErrors[interaction.requestId]}
              onResolve={(resolution) => onResolveInteraction(interaction, resolution)}
            />
          ))}
        </div>
      )}
      <div className="conversation-scroll">
        <div className="conversation-summary">
          <span>{dialogueTurns.length} {dialogueTurns.length === 1 ? "turn" : "turns"}</span>
          <span>{messageCount} {messageCount === 1 ? "message" : "messages"}</span>
          <span>Chronological</span>
        </div>
        {dialogueTurns.length === 0 ? (
          <div className="conversation-empty">
            <strong>No persisted dialogue</strong>
            <p>You can start by sending a message above.</p>
          </div>
        ) : dialogueTurns.map(({ turn, sequence }, index) => (
          <TurnView key={turn.id} turn={turn} sequence={sequence} latest={index === dialogueTurns.length - 1} />
        ))}
      </div>
    </div>
  );
}
