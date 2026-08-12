export type RenameState =
  | { status: "idle" }
  | { status: "editing"; value: string }
  | { status: "saving"; value: string }
  | { status: "error"; value: string; message: string };

export type RenameAction =
  | { type: "start"; value: string }
  | { type: "change"; value: string }
  | { type: "save" }
  | { type: "failure"; message: string }
  | { type: "success" }
  | { type: "cancel" };

export function renameReducer(state: RenameState, action: RenameAction): RenameState {
  switch (action.type) {
    case "start":
      return { status: "editing", value: action.value };
    case "change":
      return state.status === "idle" ? state : { status: "editing", value: action.value };
    case "save":
      return state.status === "editing" || state.status === "error"
        ? { status: "saving", value: state.value }
        : state;
    case "failure":
      return state.status === "saving"
        ? { status: "error", value: state.value, message: action.message }
        : state;
    case "success":
    case "cancel":
      return { status: "idle" };
  }
}
