import type { CodexSession } from "../types/session";
import { ArchiveIcon, FolderIcon, SessionsIcon, StarIcon } from "./Icons";

export type SessionView =
  | { kind: "all" }
  | { kind: "starred" }
  | { kind: "archived" }
  | { kind: "project"; project: string };

type SidebarProps = {
  sessions: CodexSession[];
  view: SessionView;
  onViewChange: (view: SessionView) => void;
};

function isActive(view: SessionView, kind: SessionView["kind"], project?: string): boolean {
  return view.kind === kind && (kind !== "project" || (view.kind === "project" && view.project === project));
}

export function Sidebar({ sessions, view, onViewChange }: SidebarProps) {
  const activeSessions = sessions.filter((session) => !session.archived);
  const archived = sessions.filter((session) => session.archived).length;
  const starred = activeSessions.filter((session) => session.pinned).length;
  const projects = [...activeSessions.reduce((counts, session) => {
    const project = session.projectName || "Unknown project";
    counts.set(project, (counts.get(project) ?? 0) + 1);
    return counts;
  }, new Map<string, number>())].sort(([a], [b]) => a.localeCompare(b));

  return (
    <aside className="sidebar">
      <nav aria-label="Session filters">
        <p className="nav-heading">Workspace</p>
        <button className={isActive(view, "all") ? "active" : ""} onClick={() => onViewChange({ kind: "all" })}>
          <SessionsIcon /><span>All sessions</span><b>{activeSessions.length}</b>
        </button>
        <button className={isActive(view, "starred") ? "active" : ""} onClick={() => onViewChange({ kind: "starred" })}>
          <StarIcon /><span>Starred</span><b>{starred}</b>
        </button>
        <button className={isActive(view, "archived") ? "active" : ""} onClick={() => onViewChange({ kind: "archived" })}>
          <ArchiveIcon /><span>Archived</span><b>{archived}</b>
        </button>

        <p className="nav-heading projects-heading">Projects</p>
        <div className="project-list">
          {projects.map(([project, count]) => (
            <button
              key={project}
              className={isActive(view, "project", project) ? "active" : ""}
              onClick={() => onViewChange({ kind: "project", project })}
              title={project}
            >
              <FolderIcon /><span>{project}</span><b>{count}</b>
            </button>
          ))}
        </div>
      </nav>
      <div className="sidebar-footer">
        <span>Name it.</span><span>Find it.</span><span>Resume it.</span>
      </div>
    </aside>
  );
}
