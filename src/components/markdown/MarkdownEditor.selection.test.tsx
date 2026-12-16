import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import MarkdownEditor from "@/components/markdown/MarkdownEditor";

const { useMarkdownSpellingMock } = vi.hoisted(() => ({
  useMarkdownSpellingMock: vi.fn(),
}));

vi.mock("@/components/markdown/useMarkdownSpelling", () => ({
  useMarkdownSpelling: useMarkdownSpellingMock,
}));

describe("MarkdownEditor spelling mirror selection", () => {
  beforeEach(() => {
    useMarkdownSpellingMock.mockReturnValue({
      languages: ["en-US"],
      preference: { enabled: true, primary: "en-US", additional: [] },
      setDraftPreference: vi.fn(),
      findings: [{ start: 0, end: 6, word: "errror" }],
      state: "ready",
      getSuggestions: vi.fn().mockResolvedValue([]),
      addWord: vi.fn().mockResolvedValue(undefined),
      startComposition: vi.fn(),
      endComposition: vi.fn(),
      recheck: vi.fn(),
    });
  });

  it("keeps the textarea text visible and the mirror stable while selecting", () => {
    const { container } = render(
      <MarkdownEditor value="errror text" onChange={vi.fn()} label="Body" />,
    );
    const textarea = screen.getByRole("textbox", { name: "Body" }) as HTMLTextAreaElement;

    expect(container.querySelector(".markdown-spelling-highlight")).toBeTruthy();
    expect(container.querySelector(".pointer-events-none .text-transparent")).toBeTruthy();
    expect(textarea.style.getPropertyValue("-webkit-text-fill-color")).toBe("");

    fireEvent.pointerDown(textarea);
    fireEvent.pointerUp(textarea);
    expect(container.querySelector(".markdown-spelling-highlight")).toBeTruthy();

    textarea.setSelectionRange(0, 6);
    fireEvent.select(textarea);

    expect(container.querySelector(".markdown-spelling-highlight")).toBeTruthy();
    expect(textarea.style.getPropertyValue("-webkit-text-fill-color")).toBe("");
  });

  it("shows a selected finding's corrections before returning to the full findings list", async () => {
    const getSuggestions = vi.fn().mockResolvedValue(["ritualista"]);
    useMarkdownSpellingMock.mockReturnValue({
      languages: ["en-US"],
      preference: { enabled: true, primary: "en-US", additional: [] },
      setDraftPreference: vi.fn(),
      findings: [
        { start: 0, end: 12, word: "ritualistico" },
        { start: 13, end: 21, word: "othererr" },
      ],
      state: "ready",
      getSuggestions,
      addWord: vi.fn().mockResolvedValue(undefined),
      startComposition: vi.fn(),
      endComposition: vi.fn(),
      recheck: vi.fn(),
    });

    const onChange = vi.fn();
    const { container, rerender } = render(
      <MarkdownEditor value="ritualistico othererr" onChange={onChange} label="Body" />,
    );

    fireEvent.click(screen.getByRole("button", { name: "2 Spelling suggestions" }));
    fireEvent.click(screen.getByRole("button", { name: "ritualistico" }));

    await screen.findByRole("button", {
      name: "Apply suggestion ritualista",
    });
    const panel = container.querySelector("#markdown-editor-spelling-findings");
    expect(panel?.textContent?.indexOf("ritualistico")).toBeLessThan(
      panel?.textContent?.indexOf("ritualista") ?? -1,
    );
    expect(screen.queryByRole("button", { name: "othererr" })).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: "Spelling suggestions" }));
    expect(screen.getByRole("button", { name: "othererr" })).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: "ritualistico" }));
    await screen.findByRole("button", {
      name: "Apply suggestion ritualista",
    });
    fireEvent.click(screen.getByRole("button", { name: "Apply suggestion ritualista" }));
    expect(onChange).toHaveBeenLastCalledWith("ritualista othererr");

    useMarkdownSpellingMock.mockReturnValue({
      languages: ["en-US"],
      preference: { enabled: true, primary: "en-US", additional: [] },
      setDraftPreference: vi.fn(),
      findings: [{ start: 11, end: 19, word: "othererr" }],
      state: "ready",
      getSuggestions,
      addWord: vi.fn().mockResolvedValue(undefined),
      startComposition: vi.fn(),
      endComposition: vi.fn(),
      recheck: vi.fn(),
    });
    rerender(<MarkdownEditor value="ritualista othererr" onChange={onChange} label="Body" />);
    expect(screen.getByRole("button", { name: "othererr" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Apply suggestion ritualista" })).toBeNull();
  });
});
