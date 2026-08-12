import { useEffect } from "react";
import type { CodexSession } from "../types/session";
import { formatRelativeTime } from "../features/sessions/format";
import { ChevronRightIcon, StarIcon } from "./Icons";

type SessionListProps = {
  sessions: CodexSession[];
  selectedId: string | null;
  heading: string;
  query: string;
  onSelect: (id: string) => void;
};

function SessionRow({ session, selected, onSelect }: { session: CodexSession; selected: boolean; onSelect: () => void }) {
  const named = Boolean(session.name?.trim());
  return (
    <button
      className={`session-row ${selected ? "selected" : ""}`}
      onClick={onSelect}
      data-session-id={session.id}
      aria-current={selected ? "true" : undefined}
    >
      <div className="session-row-top">
        <span className={`session-title ${named ? "" : "untitled"}`}>{named ? session.name : "Untitled Session"}</span>
        {session.pinned && <StarIcon className="star-filled" size={14} />}
        <ChevronRightIcon className="row-chevron" size={14} />
      </div>
      <div className="session-context">
        <span>{session.projectName || "Unknown project"}</span>
        {session.git?.branch && <><i>·</i><span className="branch">{session.git.branch}</span></>}
      </div>
      <p className="session-preview">{session.preview || "No conversation preview available."}</p>
      <span className="session-updated">Updated {formatRelativeTime(session.updatedAt)}</span>
    </button>
  );
}

export function SessionList({ sessions, selectedId, heading, query, onSelect }: SessionListProps) {
  useEffect(() => {
    if (!selectedId) return;
    const rows = document.querySelectorAll<HTMLElement>("[data-session-id]");
    const selected = [...rows].find((row) => row.dataset.sessionId === selectedId);
    selected?.scrollIntoView({ block: "nearest" });
  }, [selectedId]);

  return (
    <section className="session-list-pane" aria-label="Sessions">
      <div className="pane-heading">
        <div><h1>{heading}</h1><span>{sessions.length} {sessions.length === 1 ? "session" : "sessions"}</span></div>
      </div>
      <div className="session-scroll">
        {sessions.length ? sessions.map((session) => (
          <SessionRow
            key={session.id}
            session={session}
            selected={selectedId === session.id}
            onSelect={() => onSelect(session.id)}
          />
        )) : (
          <div className="empty-list">
            <span className="empty-glyph">⌁</span>
            <h2>{query ? "No matching sessions" : "No sessions here"}</h2>
            <p>{query ? "Try a name, branch, path, project, or session ID." : "Sessions will appear here when Codex creates them."}</p>
          </div>
        )}
      </div>
    </section>
  );
}
