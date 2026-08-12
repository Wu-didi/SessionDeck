import { useEffect, useRef, useState } from "react";
import { CloseIcon, FolderIcon } from "./Icons";

type NewSessionDialogProps = {
  initialDirectory?: string | null;
  onChooseDirectory: (initial?: string | null) => Promise<string | null>;
  onCreate: (cwd: string, message: string) => Promise<void>;
  onClose: () => void;
};

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export function NewSessionDialog({
  initialDirectory,
  onChooseDirectory,
  onCreate,
  onClose,
}: NewSessionDialogProps) {
  const messageRef = useRef<HTMLTextAreaElement>(null);
  const [cwd, setCwd] = useState(initialDirectory || "");
  const [message, setMessage] = useState("");
  const [choosing, setChoosing] = useState(false);
  const [creating, setCreating] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape" && !creating) onClose();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [creating, onClose]);

  const chooseDirectory = async () => {
    setChoosing(true);
    setError(null);
    try {
      const selected = await onChooseDirectory(cwd || initialDirectory);
      if (selected) {
        setCwd(selected);
        window.setTimeout(() => messageRef.current?.focus(), 0);
      }
    } catch (error) {
      setError(errorMessage(error));
    } finally {
      setChoosing(false);
    }
  };

  const create = async () => {
    const project = cwd.trim();
    const prompt = message.trim();
    if (!project || !prompt || creating) return;
    setCreating(true);
    setError(null);
    try {
      await onCreate(project, prompt);
    } catch (error) {
      setError(errorMessage(error));
      setCreating(false);
    }
  };

  return (
    <div className="modal-backdrop" role="presentation">
      <section className="new-session-dialog" role="dialog" aria-modal="true" aria-labelledby="new-session-title">
        <header>
          <div>
            <h2 id="new-session-title">New conversation</h2>
            <p>Choose the project Codex should work in, then send the first message.</p>
          </div>
          <button className="icon-button" onClick={onClose} disabled={creating} title="Close"><CloseIcon /></button>
        </header>

        <label className="new-session-field">
          <span>Project directory</span>
          <div className="directory-input">
            <input
              value={cwd}
              disabled={creating || choosing}
              placeholder="/path/to/project"
              onChange={(event) => setCwd(event.target.value)}
            />
            <button className="button compact" onClick={() => void chooseDirectory()} disabled={creating || choosing}>
              <FolderIcon size={14} />{choosing ? "Choosing…" : "Browse"}
            </button>
          </div>
          <small>This becomes the real working directory for the new Codex Session.</small>
        </label>

        <label className="new-session-field">
          <span>First message</span>
          <textarea
            ref={messageRef}
            value={message}
            disabled={creating}
            rows={6}
            placeholder="What would you like Codex to do?"
            onChange={(event) => setMessage(event.target.value)}
            onKeyDown={(event) => {
              if ((event.metaKey || event.ctrlKey) && event.key === "Enter") {
                event.preventDefault();
                void create();
              }
            }}
          />
        </label>

        {error && <p className="new-session-error">{error}</p>}
        <footer>
          <span>Ctrl/Cmd+Enter to create</span>
          <div>
            <button className="button ghost" onClick={onClose} disabled={creating}>Cancel</button>
            <button className="button primary" onClick={() => void create()} disabled={creating || !cwd.trim() || !message.trim()}>
              {creating ? "Creating Session…" : "Create conversation"}
            </button>
          </div>
        </footer>
      </section>
    </div>
  );
}
