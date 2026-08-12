import { AlertIcon, CheckIcon, CloseIcon, CopyIcon } from "./Icons";

export type NoticeState = {
  kind: "success" | "error";
  title: string;
  message?: string;
  command?: string;
};

type NoticeProps = {
  notice: NoticeState;
  onClose: () => void;
  onCopyCommand: (command: string) => void;
};

export function Notice({ notice, onClose, onCopyCommand }: NoticeProps) {
  return (
    <div className={`notice ${notice.kind}`} role={notice.kind === "error" ? "alert" : "status"}>
      {notice.kind === "success" ? <CheckIcon /> : <AlertIcon />}
      <div>
        <strong>{notice.title}</strong>
        {notice.message && <p>{notice.message}</p>}
        {notice.command && (
          <div className="fallback-command">
            <code>{notice.command}</code>
            <button onClick={() => onCopyCommand(notice.command!)}><CopyIcon size={14} /> Copy command</button>
          </div>
        )}
      </div>
      <button className="notice-close" onClick={onClose} aria-label="Dismiss"><CloseIcon size={14} /></button>
    </div>
  );
}
