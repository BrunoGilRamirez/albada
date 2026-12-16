import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import MarkdownContextMenu, {
  type MarkdownContextMenuLabels,
} from "@/components/markdown/MarkdownContextMenu";

const labels: MarkdownContextMenuLabels = {
  aria: "Markdown editor actions",
  cut: "Cut",
  copy: "Copy",
  paste: "Paste",
  selectAll: "Select all",
  bold: "Bold",
  italic: "Italic",
  link: "Link",
  list: "List",
  heading: "Heading",
  headingLevels: ["Heading 2", "Heading 3", "Heading 4", "Heading 5", "Heading 6"],
  boldShortcut: "Ctrl+B",
  italicShortcut: "Ctrl+I",
  linkShortcut: "Ctrl+K",
  clipboardError: "Clipboard access failed",
  corrections: "Corrections",
  addWord: "Add to dictionary",
  writingLanguage: "Writing language",
  spellingOff: "Off",
};

describe("MarkdownContextMenu", () => {
  it("exposes correction and Add Word actions only for the matching draft word", () => {
    const onAction = vi.fn();
    render(
      <MarkdownContextMenu
        x={20}
        y={20}
        labels={labels}
        hasSelection
        spellingWord="errror"
        suggestions={["error"]}
        canAddWord
        languages={["en-US"]}
        primaryLanguage="en-US"
        additionalLanguages={[]}
        spellingEnabled
        onAction={onAction}
        onClose={vi.fn()}
      />,
    );

    expect(screen.getByText("Corrections")).toBeTruthy();
    fireEvent.click(screen.getByRole("menuitem", { name: "error" }));
    expect(onAction).toHaveBeenCalledWith({ suggestion: "error" });
  });

  it("marks the primary language and additional dictionaries with menu semantics", () => {
    render(
      <MarkdownContextMenu
        x={20}
        y={20}
        labels={labels}
        hasSelection={false}
        canAddWord={false}
        languages={["en-US", "es-ES", "fr-FR"]}
        primaryLanguage="en-US"
        additionalLanguages={["es-ES"]}
        spellingEnabled
        onAction={vi.fn()}
        onClose={vi.fn()}
      />,
    );
    fireEvent.click(screen.getByRole("menuitem", { name: "Writing language" }));
    expect(screen.getByRole("menuitemradio", { name: "Off" })).not.toBeChecked();
    expect(screen.getByRole("menuitemradio", { name: "en-US" })).toBeChecked();
    expect(screen.getByRole("menuitemradio", { name: "es-ES" })).not.toBeChecked();
    expect(screen.getByRole("menuitemcheckbox", { name: "es-ES" })).toBeChecked();
  });

  it("stays open while the menu itself is scrolled", () => {
    const onClose = vi.fn();
    render(
      <MarkdownContextMenu
        x={20}
        y={20}
        labels={labels}
        hasSelection={false}
        canAddWord={false}
        languages={["en-US", "es-ES", "fr-FR"]}
        primaryLanguage=""
        additionalLanguages={[]}
        spellingEnabled={false}
        onAction={vi.fn()}
        onClose={onClose}
      />,
    );

    fireEvent.click(screen.getByRole("menuitem", { name: "Writing language" }));
    fireEvent.scroll(screen.getByRole("menu", { name: "Writing language" }));

    expect(onClose).not.toHaveBeenCalled();
  });

  it("moves up when asynchronously loaded corrections make it taller", () => {
    let menuHeight = 100;
    const originalGetBoundingClientRect = HTMLElement.prototype.getBoundingClientRect;
    const boundsSpy = vi
      .spyOn(HTMLElement.prototype, "getBoundingClientRect")
      .mockImplementation(function (this: HTMLElement) {
        if (
          this.getAttribute("role") === "menu" &&
          this.getAttribute("aria-label") === labels.aria
        ) {
          return {
            x: 0,
            y: 0,
            left: 0,
            top: 0,
            right: 220,
            bottom: menuHeight,
            width: 220,
            height: menuHeight,
            toJSON: () => ({}),
          } as DOMRect;
        }
        return originalGetBoundingClientRect.call(this);
      });

    const props = {
      x: 20,
      y: 700,
      labels,
      hasSelection: true,
      spellingWord: "errror",
      suggestions: [] as string[],
      canAddWord: true,
      languages: ["en-US"],
      primaryLanguage: "en-US",
      additionalLanguages: [] as string[],
      spellingEnabled: true,
      onAction: vi.fn(),
      onClose: vi.fn(),
    };
    const { rerender } = render(<MarkdownContextMenu {...props} />);
    expect(screen.getByRole("menu", { name: labels.aria })).toHaveStyle({ top: "660px" });

    menuHeight = 400;
    rerender(<MarkdownContextMenu {...props} suggestions={["error", "errand"]} />);
    expect(screen.getByRole("menu", { name: labels.aria })).toHaveStyle({ top: "360px" });
    boundsSpy.mockRestore();
  });
});
