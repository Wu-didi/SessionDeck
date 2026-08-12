import { useCallback, useEffect, useMemo, useReducer, useRef, useState } from "react";
import { AppServerCodexAdapter } from "./adapters/codex/AppServerCodexAdapter";
import { Header } from "./components/Header";
import { NewSessionDialog } from "./components/NewSessionDialog";
import { Notice, type NoticeState } from "./components/Notice";
import { SessionDetails } from "./components/SessionDetails";
import { SessionList } from "./components/SessionList";
import { Sidebar, type SessionView } from "./components/Sidebar";
import { searchSessions } from "./features/sessions/search";
import { renameReducer } from "./features/sessions/rename-state";
import { SessionService } from "./services/session-service";
import type { CodexSession, InteractionResolution, PendingInteraction, RuntimeStatus, SessionConversation } from "./types/session";

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

async function copyText(value: string): Promise<void> {
  await navigator.clipboard.writeText(value);
}

function headingForView(view: SessionView): string {
  if (view.kind === "starred") return "Starred";
  if (view.kind === "archived") return "Archived";
  if (view.kind === "project") return view.project;
  return "All sessions";
}

type ChatState = {
  status: "starting" | "responding";
  error?: string;
};

function wait(milliseconds: number): Promise<void> {
  return new Promise((resolve) => window.setTimeout(resolve, milliseconds));
}

export default function App() {
  const adapter = useMemo(() => new AppServerCodexAdapter(), []);
  const service = useMemo(() => new SessionService(adapter), [adapter]);
  const searchRef = useRef<HTMLInputElement>(null);
  const conversationRequestsRef = useRef(new Set<string>());
  const [sessions, setSessions] = useState<CodexSession[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [view, setView] = useState<SessionView>({ kind: "all" });
  const [runtime, setRuntime] = useState<RuntimeStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [busyAction, setBusyAction] = useState<string | null>(null);
  const [notice, setNotice] = useState<NoticeState | null>(null);
  const [conversations, setConversations] = useState<Record<string, SessionConversation>>({});
  const [conversationErrors, setConversationErrors] = useState<Record<string, string>>({});
  const [conversationLoadingId, setConversationLoadingId] = useState<string | null>(null);
  const [chatStates, setChatStates] = useState<Record<string, ChatState>>({});
  const [pendingInteractions, setPendingInteractions] = useState<Record<string, PendingInteraction[]>>({});
  const [resolvingInteractionId, setResolvingInteractionId] = useState<string | null>(null);
  const [interactionErrors, setInteractionErrors] = useState<Record<string, string>>({});
  const [newSessionOpen, setNewSessionOpen] = useState(false);
  const [renameState, renameDispatch] = useReducer(renameReducer, { status: "idle" });

  const loadConversation = useCallback(async (id: string) => {
    if (conversationRequestsRef.current.has(id)) return;
    conversationRequestsRef.current.add(id);
    setConversationLoadingId(id);
    setConversationErrors((current) => {
      const next = { ...current };
      delete next[id];
      return next;
    });
    try {
      const conversation = await adapter.getConversation(id);
      if (!conversation) throw new Error("Codex could not find this session.");
      setConversations((current) => ({ ...current, [id]: conversation }));
    } catch (error) {
      setConversationErrors((current) => ({ ...current, [id]: errorMessage(error) }));
    } finally {
      conversationRequestsRef.current.delete(id);
      setConversationLoadingId((current) => current === id ? null : current);
    }
  }, [adapter]);

  const refreshSessions = useCallback(async (showSpinner = true) => {
    if (showSpinner) setLoading(true);
    setLoadError(null);
    try {
      const next = await service.list();
      setSessions(next);
      setSelectedId((current) => current && next.some((session) => session.id === current) ? current : (next[0]?.id ?? null));
    } catch (error) {
      setLoadError(errorMessage(error));
    } finally {
      setLoading(false);
    }
  }, [service]);

  const initialize = useCallback(async () => {
    setLoading(true);
    setLoadError(null);
    try {
      const status = await adapter.runtimeStatus();
      setRuntime(status);
      if (!status.codexFound) throw new Error("Codex CLI was not found. Install Codex CLI or configure it on PATH.");
      if (!status.appServerAvailable) throw new Error(status.error || "Unable to connect to Codex App Server.");
      await refreshSessions(false);
    } catch (error) {
      setLoadError(errorMessage(error));
      setLoading(false);
    }
  }, [adapter, refreshSessions]);

  useEffect(() => { void initialize(); }, [initialize]);

  const visibleSessions = useMemo(() => {
    const byView = sessions.filter((session) => {
      if (view.kind === "archived") return Boolean(session.archived);
      if (session.archived) return false;
      if (view.kind === "starred") return Boolean(session.pinned);
      if (view.kind === "project") return (session.projectName || "Unknown project") === view.project;
      return true;
    });
    return searchSessions(byView, query);
  }, [query, sessions, view]);

  useEffect(() => {
    if (!visibleSessions.length) {
      setSelectedId(null);
    } else if (!selectedId || !visibleSessions.some((session) => session.id === selectedId)) {
      setSelectedId(visibleSessions[0].id);
    }
  }, [selectedId, visibleSessions]);

  const selected = sessions.find((session) => session.id === selectedId) ?? null;

  const monitorTurn = useCallback((sessionId: string, turnId: string) => {
    const pollResponse = async () => {
      let consecutiveErrors = 0;
      for (let attempt = 0; attempt < 600; attempt += 1) {
        await wait(attempt === 0 ? 250 : 1_000);
        try {
          const interactions = await adapter.listInteractions(sessionId);
          setPendingInteractions((current) => ({ ...current, [sessionId]: interactions }));
          const conversation = await adapter.getConversation(sessionId);
          if (!conversation) throw new Error("Codex could not reload this session.");
          consecutiveErrors = 0;
          setConversations((current) => ({ ...current, [sessionId]: conversation }));
          const turn = conversation.turns.find((entry) => entry.id === turnId);
          if (turn && turn.status.toLocaleLowerCase() !== "inprogress") {
            setChatStates((current) => {
              const next = { ...current };
              delete next[sessionId];
              return next;
            });
            setPendingInteractions((current) => ({ ...current, [sessionId]: [] }));
            await refreshSessions(false);
            return;
          }
        } catch (error) {
          consecutiveErrors += 1;
          if (consecutiveErrors < 3) continue;
          setChatStates((current) => ({
            ...current,
            [sessionId]: { status: "responding", error: `The message was sent, but refresh failed: ${errorMessage(error)}` },
          }));
          return;
        }
      }
      setChatStates((current) => ({
        ...current,
        [sessionId]: { status: "responding", error: "The response is still running. Reload the session to check it later." },
      }));
    };
    void pollResponse();
  }, [adapter, refreshSessions]);

  const handleSendMessage = useCallback(async (message: string) => {
    if (!selected) return;
    const sessionId = selected.id;
    setChatStates((current) => ({ ...current, [sessionId]: { status: "starting" } }));
    try {
      const started = await adapter.sendMessage(sessionId, message);
      setChatStates((current) => ({ ...current, [sessionId]: { status: "responding" } }));
      monitorTurn(sessionId, started.turnId);
    } catch (error) {
      const message = errorMessage(error);
      setChatStates((current) => ({ ...current, [sessionId]: { status: "starting", error: message } }));
      throw error;
    }
  }, [adapter, monitorTurn, selected]);

  const handleCreateSession = useCallback(async (cwd: string, message: string) => {
    const created = await adapter.createSession(cwd, message);
    setChatStates((current) => ({
      ...current,
      [created.sessionId]: { status: "responding" },
    }));
    setQuery("");
    setView({ kind: "all" });
    monitorTurn(created.sessionId, created.turnId);
    try {
      const nextSessions = await service.list();
      setSessions(nextSessions);
      setSelectedId(created.sessionId);
    } catch (error) {
      setLoadError(errorMessage(error));
      setNotice({
        kind: "error",
        title: "Conversation created, but the list did not refresh",
        message: "Use the refresh button to open the new Session.",
      });
    } finally {
      setNewSessionOpen(false);
    }
  }, [adapter, monitorTurn, service]);

  const handleResolveInteraction = useCallback(async (
    interaction: PendingInteraction,
    resolution: InteractionResolution,
  ) => {
    setResolvingInteractionId(interaction.requestId);
    setInteractionErrors((current) => {
      const next = { ...current };
      delete next[interaction.requestId];
      return next;
    });
    try {
      await adapter.resolveInteraction(interaction.requestId, resolution);
      setPendingInteractions((current) => ({
        ...current,
        [interaction.threadId]: (current[interaction.threadId] || [])
          .filter((entry) => entry.requestId !== interaction.requestId),
      }));
    } catch (error) {
      setInteractionErrors((current) => ({
        ...current,
        [interaction.requestId]: errorMessage(error),
      }));
    } finally {
      setResolvingInteractionId((current) => current === interaction.requestId ? null : current);
    }
  }, [adapter]);

  useEffect(() => {
    if (
      !selectedId
      || conversations[selectedId]
      || conversationErrors[selectedId]
      || conversationRequestsRef.current.has(selectedId)
    ) return;
    void loadConversation(selectedId);
  }, [conversationErrors, conversations, loadConversation, selectedId]);

  useEffect(() => {
    renameDispatch({ type: "cancel" });
  }, [selectedId]);

  const showSuccess = useCallback((title: string, message?: string) => {
    setNotice({ kind: "success", title, message });
    window.setTimeout(() => setNotice((current) => current?.title === title ? null : current), 3200);
  }, []);

  const handleRename = useCallback(async () => {
    if (!selected || renameState.status === "idle" || renameState.status === "saving") return;
    const value = renameState.value.trim();
    if (!value) return;
    renameDispatch({ type: "save" });
    try {
      await service.rename(selected.id, value);
      await refreshSessions(false);
      renameDispatch({ type: "success" });
      showSuccess("Session renamed", `Codex persisted “${value}”.`);
    } catch (error) {
      renameDispatch({ type: "failure", message: errorMessage(error) });
    }
  }, [refreshSessions, renameState, selected, service, showSuccess]);

  const handleResume = useCallback(async () => {
    if (!selected) return;
    setBusyAction("resume");
    try {
      const result = await adapter.resumeSession(selected);
      if (result.launched) {
        showSuccess(
          "Terminal launched",
          result.error || `Resuming the exact session in ${result.terminal || "your terminal"}.`,
        );
      } else {
        setNotice({
          kind: "error",
          title: "Unable to launch a terminal",
          message: result.error || "Run the command manually.",
          command: result.command,
        });
      }
    } catch (error) {
      let command: string | undefined;
      try { command = await adapter.getResumeCommand(selected); } catch { /* keep the original error */ }
      setNotice({ kind: "error", title: "Resume failed", message: errorMessage(error), command });
    } finally {
      setBusyAction(null);
    }
  }, [adapter, selected, showSuccess]);

  const handlePin = useCallback(async () => {
    if (!selected) return;
    const pinned = !selected.pinned;
    try {
      await adapter.setPinned(selected.id, pinned);
      setSessions((current) => current.map((session) => session.id === selected.id ? { ...session, pinned } : session));
      showSuccess(pinned ? "Session pinned" : "Session unpinned");
    } catch (error) {
      setNotice({ kind: "error", title: "Pin update failed", message: errorMessage(error) });
    }
  }, [adapter, selected, showSuccess]);

  const handleArchive = useCallback(async () => {
    if (!selected) return;
    setBusyAction("archive");
    try {
      if (selected.archived) await adapter.unarchiveSession(selected.id);
      else await adapter.archiveSession(selected.id);
      await refreshSessions(false);
      showSuccess(selected.archived ? "Session unarchived" : "Session archived");
    } catch (error) {
      setNotice({ kind: "error", title: "Archive update failed", message: errorMessage(error) });
    } finally {
      setBusyAction(null);
    }
  }, [adapter, refreshSessions, selected, showSuccess]);

  const handleCopyCommand = useCallback(async () => {
    if (!selected) return;
    try {
      await copyText(await adapter.getResumeCommand(selected));
      showSuccess("Resume command copied");
    } catch (error) {
      setNotice({ kind: "error", title: "Copy failed", message: errorMessage(error) });
    }
  }, [adapter, selected, showSuccess]);

  const handleCopyId = useCallback(async () => {
    if (!selected) return;
    try {
      await copyText(selected.id);
      showSuccess("Session ID copied");
    } catch (error) {
      setNotice({ kind: "error", title: "Copy failed", message: errorMessage(error) });
    }
  }, [selected, showSuccess]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      const inField = target?.tagName === "INPUT" || target?.tagName === "TEXTAREA" || target?.isContentEditable;
      if ((event.metaKey || event.ctrlKey) && event.key.toLocaleLowerCase() === "k") {
        event.preventDefault();
        searchRef.current?.focus();
        searchRef.current?.select();
        return;
      }
      if (event.key === "Escape") {
        if (newSessionOpen) return;
        if (renameState.status !== "idle") renameDispatch({ type: "cancel" });
        else if (query) setQuery("");
        return;
      }
      if (inField) return;
      if (event.key === "F2" && selected) {
        event.preventDefault();
        renameDispatch({ type: "start", value: selected.name || "" });
      }
      if ((event.key === "ArrowDown" || event.key === "ArrowUp") && visibleSessions.length) {
        event.preventDefault();
        const index = Math.max(0, visibleSessions.findIndex((session) => session.id === selectedId));
        const delta = event.key === "ArrowDown" ? 1 : -1;
        const next = Math.min(visibleSessions.length - 1, Math.max(0, index + delta));
        setSelectedId(visibleSessions[next].id);
      }
      if ((event.metaKey || event.ctrlKey) && event.key === "Enter" && selected) {
        event.preventDefault();
        void handleResume();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [handleResume, newSessionOpen, query, renameState.status, selected, selectedId, visibleSessions]);

  return (
    <main className="app-shell">
      <Header
        query={query}
        searchRef={searchRef}
        onQueryChange={setQuery}
        onRefresh={() => void initialize()}
        refreshing={loading}
        connected={Boolean(runtime?.appServerAvailable && !loadError)}
        version={runtime?.codexVersion}
        onNewSession={() => setNewSessionOpen(true)}
        newSessionDisabled={!runtime?.appServerAvailable}
      />

      {loadError && !sessions.length ? (
        <section className="fatal-state">
          <div className="fatal-icon">!</div>
          <h1>{runtime?.codexFound === false ? "Codex CLI was not found" : "Unable to load Codex sessions"}</h1>
          <p>{loadError}</p>
          <button className="button primary" onClick={() => void initialize()}>Retry connection</button>
          <small>SessionDeck keeps all data local and never modifies Codex history files directly.</small>
        </section>
      ) : (
        <div className="workspace">
          <Sidebar sessions={sessions} view={view} onViewChange={setView} />
          <SessionList
            sessions={visibleSessions}
            selectedId={selectedId}
            heading={headingForView(view)}
            query={query}
            onSelect={setSelectedId}
          />
          <SessionDetails
            session={selected}
            renameState={renameState}
            renameDispatch={renameDispatch}
            onRename={() => void handleRename()}
            onResume={() => void handleResume()}
            onCopyId={() => void handleCopyId()}
            onCopyCommand={() => void handleCopyCommand()}
            onTogglePin={() => void handlePin()}
            onToggleArchive={() => void handleArchive()}
            busyAction={busyAction}
            conversation={selected ? conversations[selected.id] : undefined}
            conversationLoading={Boolean(selected && (
              conversationLoadingId === selected.id
              || (!conversations[selected.id] && !conversationErrors[selected.id])
            ))}
            conversationError={selected ? conversationErrors[selected.id] : null}
            onRetryConversation={() => {
              if (selected) void loadConversation(selected.id);
            }}
            onSendMessage={handleSendMessage}
            conversationSending={Boolean(selected && chatStates[selected.id] && !chatStates[selected.id].error)}
            conversationSendError={selected ? chatStates[selected.id]?.error : null}
            pendingInteractions={selected ? pendingInteractions[selected.id] || [] : []}
            resolvingInteractionId={resolvingInteractionId}
            interactionErrors={interactionErrors}
            onResolveInteraction={handleResolveInteraction}
          />
        </div>
      )}

      {notice && <Notice notice={notice} onClose={() => setNotice(null)} onCopyCommand={(command) => void copyText(command).then(() => showSuccess("Resume command copied"))} />}
      {!notice && loadError && sessions.length > 0 && (
        <Notice
          notice={{ kind: "error", title: "Session refresh failed", message: `${loadError} Use the refresh button to retry.` }}
          onClose={() => setLoadError(null)}
          onCopyCommand={() => undefined}
        />
      )}
      {newSessionOpen && (
        <NewSessionDialog
          initialDirectory={selected?.cwd}
          onChooseDirectory={(initial) => adapter.chooseProjectDirectory(initial)}
          onCreate={handleCreateSession}
          onClose={() => setNewSessionOpen(false)}
        />
      )}
    </main>
  );
}
