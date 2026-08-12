const STORAGE_KEY = "sessiondeck.pinned-session-ids.v1";

function storage(): Storage | null {
  return typeof window === "undefined" ? null : window.localStorage;
}

export function readPinnedIds(): Set<string> {
  const value = storage()?.getItem(STORAGE_KEY);
  if (!value) return new Set();

  try {
    const ids: unknown = JSON.parse(value);
    return Array.isArray(ids)
      ? new Set(ids.filter((id): id is string => typeof id === "string"))
      : new Set();
  } catch {
    return new Set();
  }
}

export function writePinnedIds(ids: Set<string>): void {
  storage()?.setItem(STORAGE_KEY, JSON.stringify([...ids].sort()));
}
