import { beforeEach, describe, expect, it, vi } from "vitest";

const { isTauriMock, readTextMock, writeTextMock } = vi.hoisted(() => ({
  isTauriMock: vi.fn(),
  readTextMock: vi.fn(),
  writeTextMock: vi.fn(),
}));
vi.mock("@tauri-apps/api/core", () => ({ isTauri: isTauriMock }));
vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({
  readText: readTextMock,
  writeText: writeTextMock,
}));

import { readEditorClipboardText, writeEditorClipboardText } from "@/lib/editorClipboard";

describe("editorClipboard", () => {
  beforeEach(() => {
    isTauriMock.mockReset();
    readTextMock.mockReset();
    writeTextMock.mockReset();
  });

  it("uses Tauri plain-text APIs only when requested", async () => {
    isTauriMock.mockReturnValue(true);
    readTextMock.mockResolvedValue("plain text");
    writeTextMock.mockResolvedValue(undefined);
    await expect(readEditorClipboardText()).resolves.toBe("plain text");
    await expect(writeEditorClipboardText("plain text")).resolves.toBeUndefined();
    expect(readTextMock).toHaveBeenCalledOnce();
    expect(writeTextMock).toHaveBeenCalledExactlyOnceWith("plain text");
  });

  it("uses browser clipboard in development and propagates denied access", async () => {
    isTauriMock.mockReturnValue(false);
    const read = vi.fn().mockResolvedValue("browser text");
    const write = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, "clipboard", {
      configurable: true,
      value: { readText: read, writeText: write },
    });
    await expect(readEditorClipboardText()).resolves.toBe("browser text");
    await expect(writeEditorClipboardText("browser text")).resolves.toBeUndefined();
    expect(read).toHaveBeenCalledOnce();
    expect(write).toHaveBeenCalledExactlyOnceWith("browser text");

    read.mockRejectedValueOnce(new Error("denied"));
    await expect(readEditorClipboardText()).rejects.toThrow("denied");
  });
});
