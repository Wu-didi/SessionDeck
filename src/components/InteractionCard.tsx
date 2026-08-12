import { useMemo, useState } from "react";
import type { InteractionResolution, PendingInteraction } from "../types/session";

type InteractionCardProps = {
  interaction: PendingInteraction;
  resolving: boolean;
  error?: string | null;
  onResolve: (resolution: InteractionResolution) => Promise<void>;
};

const actionLabels: Record<string, string> = {
  allow_once: "Allow once",
  allow_session: "Allow for session",
  decline: "Deny",
  cancel: "Cancel",
};

export function InteractionCard({ interaction, resolving, error, onResolve }: InteractionCardProps) {
  const [answers, setAnswers] = useState<Record<string, string>>({});
  const isQuestion = interaction.kind === "user_input";
  const canSubmit = useMemo(
    () => interaction.questions.every((question) => (answers[question.id] || "").trim()),
    [answers, interaction.questions],
  );

  const submitAnswers = () => onResolve({
    action: "submit",
    answers: Object.fromEntries(
      Object.entries(answers).map(([id, answer]) => [id, [answer.trim()]]),
    ),
  });

  return (
    <section className={`interaction-card ${interaction.kind}`} aria-live="polite">
      <div className="interaction-heading">
        <span className="interaction-shield">!</span>
        <div><strong>{interaction.title}</strong><small>This turn is paused until you respond.</small></div>
      </div>
      {interaction.reason && <p className="interaction-reason">{interaction.reason}</p>}
      {interaction.command && <pre className="interaction-command"><code>{interaction.command}</code></pre>}
      {interaction.cwd && <div className="interaction-detail"><b>Directory</b><code>{interaction.cwd}</code></div>}
      {interaction.details.map((detail) => (
        <div className="interaction-detail" key={`${detail.label}-${detail.value}`}>
          <b>{detail.label}</b><pre>{detail.value}</pre>
        </div>
      ))}

      {isQuestion && (
        <div className="interaction-questions">
          {interaction.questions.map((question) => (
            <label key={question.id}>
              <b>{question.header || "Question"}</b>
              <span>{question.question}</span>
              {question.options.length > 0 ? (
                <select
                  value={answers[question.id] || ""}
                  disabled={resolving}
                  onChange={(event) => setAnswers((current) => ({ ...current, [question.id]: event.target.value }))}
                >
                  <option value="">Select…</option>
                  {question.options.map((option) => (
                    <option key={option.label} value={option.label}>{option.label}{option.description ? ` — ${option.description}` : ""}</option>
                  ))}
                </select>
              ) : (
                <input
                  type={question.isSecret ? "password" : "text"}
                  value={answers[question.id] || ""}
                  disabled={resolving}
                  autoComplete="off"
                  onChange={(event) => setAnswers((current) => ({ ...current, [question.id]: event.target.value }))}
                />
              )}
            </label>
          ))}
        </div>
      )}

      <div className="interaction-actions">
        {isQuestion ? (
          <>
            <button className="button primary compact" disabled={resolving || !canSubmit} onClick={() => void submitAnswers()}>
              {resolving ? "Sending…" : "Submit answer"}
            </button>
            <button className="button ghost compact" disabled={resolving} onClick={() => void onResolve({ action: "cancel" })}>Cancel turn</button>
          </>
        ) : interaction.availableActions.map((action) => (
          <button
            key={action}
            className={`button compact ${action === "allow_once" ? "primary" : action === "decline" ? "danger-button" : "ghost"}`}
            disabled={resolving}
            onClick={() => void onResolve({ action })}
          >
            {resolving ? "Resolving…" : (actionLabels[action] || action)}
          </button>
        ))}
      </div>
      {interaction.availableActions.includes("allow_session") && !isQuestion && (
        <small className="interaction-scope-note">“Allow for session” applies to matching access for the remainder of this Codex session.</small>
      )}
      {error && <p className="interaction-error">{error}</p>}
    </section>
  );
}
