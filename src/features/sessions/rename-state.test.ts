import { describe, expect, it } from "vitest";
import { renameReducer, type RenameState } from "./rename-state";

describe("rename reducer", () => {
  it("moves from edit to save and closes only after confirmed success", () => {
    let state: RenameState = renameReducer({ status: "idle" }, { type: "start", value: "Old name" });
    state = renameReducer(state, { type: "change", value: "Progressive Noise" });
    state = renameReducer(state, { type: "save" });
    expect(state).toEqual({ status: "saving", value: "Progressive Noise" });
    state = renameReducer(state, { type: "success" });
    expect(state).toEqual({ status: "idle" });
  });

  it("keeps the entered name available for retry after failure", () => {
    let state: RenameState = { status: "editing", value: "Progressive Noise" };
    state = renameReducer(state, { type: "save" });
    state = renameReducer(state, { type: "failure", message: "App Server unavailable" });
    expect(state).toEqual({
      status: "error",
      value: "Progressive Noise",
      message: "App Server unavailable",
    });
    expect(renameReducer(state, { type: "save" })).toEqual({ status: "saving", value: "Progressive Noise" });
  });

  it("cancels without changing any session data", () => {
    const state: RenameState = { status: "editing", value: "Draft" };
    expect(renameReducer(state, { type: "cancel" })).toEqual({ status: "idle" });
  });
});
