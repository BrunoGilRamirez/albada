import { beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock, isTauriMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  isTauriMock: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock, isTauri: isTauriMock }));

import {
  addWordToNativeDictionary,
  checkMarkdownSpelling,
  listSpellingLanguages,
  suggestSpellings,
} from "@/lib/api/markdownApi";

describe("markdownApi", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    isTauriMock.mockReturnValue(false);
  });

  it("returns a validated canonical language list", async () => {
    invokeMock.mockResolvedValue(["de-DE", "en-US"]);
    await expect(listSpellingLanguages()).resolves.toEqual(["de-DE", "en-US"]);
    expect(invokeMock).toHaveBeenCalledExactlyOnceWith("list_spelling_languages", undefined);
  });

  it("rejects an invalid provider response", async () => {
    invokeMock.mockResolvedValue(["en-US", 12]);
    await expect(listSpellingLanguages()).rejects.toThrow();
  });

  it("uses the existing add-word command and exact payload", async () => {
    invokeMock.mockResolvedValue(undefined);
    await expect(addWordToNativeDictionary("Albada", "en-US")).resolves.toBeUndefined();
    expect(invokeMock).toHaveBeenCalledExactlyOnceWith("add_word_to_native_dictionary", {
      word: "Albada",
      language: "en-US",
    });
  });

  it("validates UTF-16 spelling ranges and sends the exact private payload", async () => {
    invokeMock.mockResolvedValue([{ start: 8, end: 14 }]);
    await expect(checkMarkdownSpelling("😀 hola errror", ["en-US"])).resolves.toEqual([
      { start: 8, end: 14 },
    ]);
    expect(invokeMock).toHaveBeenCalledExactlyOnceWith("check_markdown_spelling", {
      text: "😀 hola errror",
      languages: ["en-US"],
    });
  });

  it("rejects malformed and out-of-bounds spelling ranges", async () => {
    invokeMock.mockResolvedValue([{ start: 2, end: 2 }]);
    await expect(checkMarkdownSpelling("bad", ["en-US"])).rejects.toThrow();
    invokeMock.mockResolvedValue([{ start: 2, end: 4 }]);
    await expect(checkMarkdownSpelling("bad", ["en-US"])).rejects.toThrow();
  });

  it("limits suggestions to eight validated strings", async () => {
    invokeMock.mockResolvedValue(["Albada", "Alba"]);
    await expect(suggestSpellings("Albadda", "en-US")).resolves.toEqual(["Albada", "Alba"]);
    expect(invokeMock).toHaveBeenCalledExactlyOnceWith("suggest_spellings", {
      word: "Albadda",
      language: "en-US",
    });
    invokeMock.mockResolvedValue(Array.from({ length: 9 }, (_, index) => `suggestion-${index}`));
    await expect(suggestSpellings("Albadda", "en-US")).rejects.toThrow();
  });
});
