import { PlusIcon, RefreshIcon, SearchIcon } from "./Icons";

type HeaderProps = {
  query: string;
  searchRef: React.RefObject<HTMLInputElement>;
  onQueryChange: (value: string) => void;
  onRefresh: () => void;
  refreshing: boolean;
  connected: boolean;
  version?: string | null;
  onNewSession: () => void;
  newSessionDisabled?: boolean;
};

export function Header({
  query,
  searchRef,
  onQueryChange,
  onRefresh,
  refreshing,
  connected,
  version,
  onNewSession,
  newSessionDisabled,
}: HeaderProps) {
  return (
    <header className="app-header">
      <div className="brand" aria-label="SessionDeck">
        <span className="brand-mark" aria-hidden="true"><i /><i /><i /></span>
        <span className="brand-name">SessionDeck</span>
        <span className="brand-beta">LOCAL</span>
      </div>

      <div className="header-search">
        <SearchIcon size={15} />
        <input
          ref={searchRef}
          value={query}
          onChange={(event) => onQueryChange(event.target.value)}
          placeholder="Search name, project, branch, path or ID"
          aria-label="Search sessions"
        />
        <kbd>⌘ K</kbd>
      </div>

      <div className="runtime-info" title={version ? `Codex ${version}` : undefined}>
        <button className="button primary compact new-session-button" onClick={onNewSession} disabled={newSessionDisabled}>
          <PlusIcon size={14} />New conversation
        </button>
        <span className={`status-dot ${connected ? "online" : "offline"}`} />
        <span>{connected ? "Codex connected" : "Disconnected"}</span>
        <button className="icon-button" onClick={onRefresh} disabled={refreshing} title="Refresh sessions">
          <RefreshIcon className={refreshing ? "spin" : ""} />
        </button>
      </div>
    </header>
  );
}
