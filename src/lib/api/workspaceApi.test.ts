import { beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock, isTauriMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  isTauriMock: vi.fn(),
}));
vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock, isTauri: isTauriMock }));

import { getWritingSpellingPreference, setWritingSpellingPreference } from "@/lib/api/workspaceApi";

describe("workspace writing spelling API", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    isTauriMock.mockReturnValue(false);
  });

  it("returns null for automatic selection and validates stored preferences", async () => {
    invokeMock.mockResolvedValueOnce(null);
    await expect(getWritingSpellingPreference("workspace-1")).resolves.toBeNull();
    invokeMock.mockResolvedValueOnce({ enabled: true, primary: "es-ES", additional: ["en-US"] });
    await expect(getWritingSpellingPreference("workspace-1")).resolves.toEqual({
      enabled: true,
      primary: "es-ES",
      additional: ["en-US"],
    });
    expect(invokeMock).toHaveBeenLastCalledWith("get_writing_spelling_preference", {
      workspaceId: "workspace-1",
    });
  });

  it("sends the preference with the expected command payload and validates the response", async () => {
    const preference = { enabled: false, primary: "fr-FR", additional: ["de-DE"] };
    invokeMock.mockResolvedValue(preference);
    await expect(setWritingSpellingPreference("workspace-1", preference)).resolves.toEqual(
      preference,
    );
    expect(invokeMock).toHaveBeenCalledExactlyOnceWith("set_writing_spelling_preference", {
      workspaceId: "workspace-1",
      preference,
    });
    invokeMock.mockResolvedValue({ enabled: true, primary: "", additional: [] });
    await expect(setWritingSpellingPreference("workspace-1", preference)).rejects.toThrow();
  });
});
