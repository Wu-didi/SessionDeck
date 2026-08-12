import { useEffect, useRef, useState } from "react";
import type { Dispatch } from "react";
import type { RenameAction, RenameState } from "../features/sessions/rename-state";
import { formatDateTime } from "../features/sessions/format";
import type { CodexSession, InteractionResolution, PendingInteraction, SessionConversation } from "../types/session";
import { ArchiveIcon, CopyIcon, EditIcon, PlayIcon, StarIcon, TerminalIcon } from "./Icons";
import { ConversationView } from "./ConversationView";

type SessionDetailsProps = {
  session: CodexSession | null;
  renameState: RenameState;
  renameDispatch: Dispatch<RenameAction>;
  onRename: () => void;
  onResume: () => void;
  onCopyId: () => void;
  onCopyCommand: () => void;
  onTogglePin: () => void;
  onToggleArchive: () => void;
  busyAction: string | null;
  conversation?: SessionConversation;
  conversationLoading: boolean;
  conversationError?: string | null;
  onRetryConversation: () => void;
  onSendMessage: (message: string) => Promise<void>;
  conversationSending: boolean;
  conversationSendError?: string | null;
  pendingInteractions: PendingInteraction[];
  resolvingInteractionId?: string | null;
  interactionErrors: Record<string, string>;
  onResolveInteraction: (interaction: PendingInteraction, resolution: InteractionResolution) => Promise<void>;
};

function DetailField({ label, value, mono = false, copyable = false, onCopy }: {
  label: string;
  value?: string | null;
  mono?: boolean;
  copyable?: boolean;
  onCopy?: () => void;
}) {
  return (
    <div className="detail-field">
      <dt>{label}</dt>
      <dd className={mono ? "mono" : ""} title={value || undefined}>
        <span>{value || "Not available"}</span>
        {copyable && value && <button className="inline-copy" onClick={onCopy} title={`Copy ${label}`}><CopyIcon size={14} /></button>}
      </dd>
    </div>
  );
}

export function SessionDetails({
  session,
  renameState,
  renameDispatch,
  onRename,
  onResume,
  onCopyId,
  onCopyCommand,
  onTogglePin,
  onToggleArchive,
  busyAction,
  conversation,
  conversationLoading,
  conversationError,
  onRetryConversation,
  onSendMessage,
  conversationSending,
  conversationSendError,
  pendingInteractions,
  resolvingInteractionId,
  interactionErrors,
  onResolveInteraction,
}: SessionDetailsProps) {
  const inputRef = useRef<HTMLInputElement>(null);
  const [tab, setTab] = useState<"conversation" | "details">("conversation");
  useEffect(() => {
    if (renameState.status === "editing" || renameState.status === "error") {
      inputRef.current?.focus();
      inputRef.current?.select();
    }
  }, [renameState.status]);
  useEffect(() => setTab("conversation"), [session?.id]);

  if (!session) {
    return (
      <aside className="details-pane empty-details">
        <div className="deck-illustration"><i /><i /><i /></div>
        <h2>Select a session</h2>
        <p>Inspect its project, path, Git context, and exact resume ID.</p>
        <div className="shortcut-list"><span><kbd>↑</kbd><kbd>↓</kbd> Navigate</span><span><kbd>F2</kbd> Rename</span></div>
      </aside>
    );
  }

  const isRenaming = renameState.status !== "idle";
  const renameValue = isRenaming ? renameState.value : "";
  return (
    <aside className="details-pane">
      <div className="details-header">
        <div className="details-project"><span>{session.projectName || "Unknown project"}</span>{session.archived && <b>ARCHIVED</b>}</div>
        {isRenaming ? (
          <div className="rename-editor">
            <input
              ref={inputRef}
              value={renameValue}
              disabled={renameState.status === "saving"}
              onChange={(event) => renameDispatch({ type: "change", value: event.target.value })}
              onKeyDown={(event) => {
                if (event.key === "Enter") onRename();
                if (event.key === "Escape") renameDispatch({ type: "cancel" });
              }}
              aria-label="Session name"
            />
            <button className="button primary compact" onClick={onRename} disabled={renameState.status === "saving" || !renameValue.trim()}>
              {renameState.status === "saving" ? "Saving…" : "Save"}
            </button>
            <button className="button ghost compact" onClick={() => renameDispatch({ type: "cancel" })} disabled={renameState.status === "saving"}>Cancel</button>
            {renameState.status === "error" && <p className="field-error">{renameState.message} <button onClick={onRename}>Retry</button></p>}
          </div>
        ) : (
          <div className="title-line">
            <div>
              <h2 className={session.name ? "" : "untitled"}>{session.name || "Untitled Session"}</h2>
              {!session.name && <span className="inferred-label">No explicit name</span>}
            </div>
            <button className="icon-button" onClick={() => renameDispatch({ type: "start", value: session.name || "" })} title="Rename (F2)"><EditIcon /></button>
          </div>
        )}
        <p className="details-preview">{session.preview || "No conversation preview available."}</p>
      </div>

      <div className="primary-actions">
        <button className="button primary resume-button" onClick={onResume} disabled={busyAction === "resume"}>
          <PlayIcon />{busyAction === "resume" ? "Launching…" : "Resume session"}
        </button>
        <button className={`button icon-action ${session.pinned ? "active" : ""}`} onClick={onTogglePin} title={session.pinned ? "Unpin" : "Pin"}><StarIcon /></button>
        <button className="button icon-action" onClick={onCopyCommand} title="Copy resume command"><TerminalIcon /></button>
      </div>

      <div className="details-tabs" role="tablist" aria-label="Session view">
        <button role="tab" aria-selected={tab === "conversation"} className={tab === "conversation" ? "active" : ""} onClick={() => setTab("conversation")}>Conversation</button>
        <button role="tab" aria-selected={tab === "details"} className={tab === "details" ? "active" : ""} onClick={() => setTab("details")}>Information</button>
      </div>

      {tab === "conversation" ? (
        <ConversationView
          conversation={conversation}
          loading={conversationLoading}
          error={conversationError}
          onRetry={onRetryConversation}
          onSend={onSendMessage}
          sending={conversationSending}
          sendError={conversationSendError}
          interactions={pendingInteractions}
          resolvingInteractionId={resolvingInteractionId}
          interactionErrors={interactionErrors}
          onResolveInteraction={onResolveInteraction}
        />
      ) : <div className="details-scroll">
        <section className="detail-section">
          <h3>Session</h3>
          <dl>
            <DetailField label="Session ID" value={session.id} mono copyable onCopy={onCopyId} />
            <DetailField label="Project" value={session.projectName} />
            <DetailField label="Working directory" value={session.cwd} mono />
            <DetailField label="Created" value={formatDateTime(session.createdAt)} />
            <DetailField label="Last updated" value={formatDateTime(session.updatedAt)} />
          </dl>
        </section>

        <section className="detail-section">
          <h3>Git context</h3>
          <dl>
            <DetailField label="Branch" value={session.git?.branch} mono />
            <DetailField label="Commit" value={session.git?.sha} mono />
            <DetailField label="Origin" value={session.git?.originUrl} mono />
          </dl>
        </section>

        <section className="detail-section detail-management">
          <h3>Manage</h3>
          <button className="text-action" onClick={onToggleArchive} disabled={busyAction === "archive"}>
            <ArchiveIcon />{session.archived ? "Unarchive session" : "Archive session"}
          </button>
          <p>{session.archived ? "Return this session to the active workspace." : "Hide this session from active project views."}</p>
        </section>
      </div>}
    </aside>
  );
}
