import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useMarkdownSpelling } from "@/components/markdown/useMarkdownSpelling";
import { checkMarkdownSpelling, listSpellingLanguages } from "@/lib/api/markdownApi";
import { ensureDefaultWorkspace, getWritingSpellingPreference } from "@/lib/api/workspaceApi";

vi.mock("@tauri-apps/api/core", () => ({ isTauri: () => true }));
vi.mock("@/lib/tauri", () => ({
  dedupeInFlight: (_key: string, factory: () => Promise<unknown>) => factory(),
}));
vi.mock("@/lib/api/markdownApi", () => ({
  addWordToNativeDictionary: vi.fn(),
  checkMarkdownSpelling: vi.fn(),
  listSpellingLanguages: vi.fn(),
  suggestSpellings: vi.fn(),
}));
vi.mock("@/lib/api/workspaceApi", () => ({
  ensureDefaultWorkspace: vi.fn(),
  getWritingSpellingPreference: vi.fn(),
}));

function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((done) => (resolve = done));
  return { promise, resolve };
}

async function flushLoading() {
  await act(async () => {
    await Promise.resolve();
    await Promise.resolve();
    await Promise.resolve();
    await Promise.resolve();
  });
}

describe("useMarkdownSpelling", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    vi.mocked(listSpellingLanguages).mockReset().mockResolvedValue(["en-US", "es-ES"]);
    vi.mocked(ensureDefaultWorkspace)
      .mockReset()
      .mockResolvedValue({ id: "workspace-1" } as never);
    vi.mocked(getWritingSpellingPreference).mockReset().mockResolvedValue({
      enabled: true,
      primary: "en-US",
      additional: [],
    });
    vi.mocked(checkMarkdownSpelling).mockReset().mockResolvedValue([]);
  });

  afterEach(() => vi.useRealTimers());

  it("debounces checks by 300 ms and reports UTF-16 findings", async () => {
    vi.mocked(checkMarkdownSpelling).mockResolvedValue([{ start: 8, end: 14 }]);
    const { result, rerender } = renderHook(({ value }) => useMarkdownSpelling(value), {
      initialProps: { value: "😀 hola errror" },
    });
    await flushLoading();
    expect(result.current.preference.primary).toBe("en-US");
    rerender({ value: "😀 hola errror" });
    await act(async () => vi.advanceTimersByTimeAsync(299));
    expect(checkMarkdownSpelling).not.toHaveBeenCalled();
    await act(async () => vi.advanceTimersByTimeAsync(1));
    expect(result.current.findings).toEqual([{ start: 8, end: 14, word: "errror" }]);
  });

  it("keeps only the newest revision queued while one provider request is pending", async () => {
    const first = deferred<Array<{ start: number; end: number }>>();
    vi.mocked(checkMarkdownSpelling).mockReturnValueOnce(first.promise).mockResolvedValueOnce([]);
    const { rerender } = renderHook(({ value }) => useMarkdownSpelling(value), {
      initialProps: { value: "first" },
    });
    await flushLoading();
    expect(getWritingSpellingPreference).toHaveBeenCalled();
    await act(async () => vi.advanceTimersByTimeAsync(300));
    expect(checkMarkdownSpelling).toHaveBeenCalledTimes(1);
    rerender({ value: "older queued" });
    await act(async () => vi.advanceTimersByTimeAsync(300));
    rerender({ value: "newest queued" });
    await act(async () => vi.advanceTimersByTimeAsync(300));
    await act(async () => {
      first.resolve([]);
      await Promise.resolve();
      await Promise.resolve();
    });
    expect(checkMarkdownSpelling).toHaveBeenCalledTimes(2);
    expect(checkMarkdownSpelling).toHaveBeenLastCalledWith("newest queued", ["en-US"]);
  });

  it("drops an outdated result after the writing language changes", async () => {
    const first = deferred<Array<{ start: number; end: number }>>();
    vi.mocked(checkMarkdownSpelling).mockReturnValueOnce(first.promise).mockResolvedValueOnce([]);
    const { result, rerender } = renderHook(({ value }) => useMarkdownSpelling(value), {
      initialProps: { value: "errror" },
    });
    await flushLoading();
    expect(result.current.preference.primary).toBe("en-US");
    await act(async () => vi.advanceTimersByTimeAsync(300));
    act(() =>
      result.current.setDraftPreference({ enabled: true, primary: "es-ES", additional: [] }),
    );
    await act(async () => vi.advanceTimersByTimeAsync(300));
    await act(async () => {
      first.resolve([{ start: 0, end: 6 }]);
      await Promise.resolve();
      await Promise.resolve();
    });
    expect(checkMarkdownSpelling).toHaveBeenCalledTimes(2);
    expect(checkMarkdownSpelling).toHaveBeenLastCalledWith("errror", ["es-ES"]);
    rerender({ value: "changed" });
    expect(result.current.findings).toEqual([]);
  });

  it("suspends checking during IME composition", async () => {
    const { result } = renderHook(() => useMarkdownSpelling("入力"));
    await flushLoading();
    expect(result.current.preference.primary).toBe("en-US");
    act(() => result.current.startComposition());
    await act(async () => vi.advanceTimersByTimeAsync(300));
    expect(checkMarkdownSpelling).not.toHaveBeenCalled();
    act(() => result.current.endComposition());
    await act(async () => vi.advanceTimersByTimeAsync(300));
    expect(checkMarkdownSpelling).toHaveBeenCalledOnce();
  });

  it("limits draft language selection to one primary and three additional dictionaries", async () => {
    const { result } = renderHook(() => useMarkdownSpelling(""));
    await flushLoading();

    act(() =>
      result.current.setDraftPreference({
        enabled: true,
        primary: "en-US",
        additional: ["es-ES", "fr-FR", "de-DE", "it-IT"],
      }),
    );

    expect(result.current.preference).toEqual({
      enabled: true,
      primary: "en-US",
      additional: ["es-ES", "fr-FR", "de-DE"],
    });
  });
});
