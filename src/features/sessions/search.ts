import type { CodexSession } from "../../types/session";

export function matchesSession(session: CodexSession, query: string): boolean {
  const needle = query.trim().toLocaleLowerCase();
  if (!needle) return true;

  return [
    session.name,
    session.id,
    session.projectName,
    session.cwd,
    session.preview,
    session.git?.branch,
  ].some((value) => value?.toLocaleLowerCase().includes(needle));
}

export function searchSessions(sessions: CodexSession[], query: string): CodexSession[] {
  return sessions.filter((session) => matchesSession(session, query));
}
