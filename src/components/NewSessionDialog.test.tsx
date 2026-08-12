import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import { NewSessionDialog } from "./NewSessionDialog";

describe("NewSessionDialog", () => {
  it("starts from the selected Session project and requires a first message", () => {
    const html = renderToStaticMarkup(
      <NewSessionDialog
        initialDirectory="/workspace/sessiondeck"
        onChooseDirectory={vi.fn().mockResolvedValue(null)}
        onCreate={vi.fn().mockResolvedValue(undefined)}
        onClose={vi.fn()}
      />,
    );

    expect(html).toContain("New conversation");
    expect(html).toContain("/workspace/sessiondeck");
    expect(html).toContain("Project directory");
    expect(html).toContain("First message");
    expect(html).toContain("Browse");
    expect(html).toContain("Create conversation");
  });
});
