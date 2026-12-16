import { beforeEach, describe, expect, it, vi } from "vitest";

const { invokeMock, isTauriMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  isTauriMock: vi.fn(),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: invokeMock,
  isTauri: isTauriMock,
}));

import { getStartupState, setStartupEnabled } from "@/lib/api/startupApi";

describe("startupApi", () => {
  beforeEach(() => {
    invokeMock.mockReset();
    isTauriMock.mockReset();
    isTauriMock.mockReturnValue(false);
  });

  it.each(["enabled", "disabled", "unsupported"] as const)(
    "validates and returns the %s state",
    async (state) => {
      invokeMock.mockResolvedValue(state);
      await expect(getStartupState()).resolves.toBe(state);
      expect(invokeMock).toHaveBeenCalledWith("get_startup_state", undefined);
    },
  );

  it.each([
    [true, "enabled"],
    [false, "disabled"],
  ] as const)(
    "sends a boolean toggle payload and returns the confirmed state",
    async (enabled, state) => {
      invokeMock.mockResolvedValue(state);
      await expect(setStartupEnabled(enabled)).resolves.toBe(state);
      expect(invokeMock).toHaveBeenCalledExactlyOnceWith("set_startup_enabled", { enabled });
    },
  );

  it("rejects an invalid native response", async () => {
    invokeMock.mockResolvedValue("maybe");
    await expect(getStartupState()).rejects.toThrow();
  });

  it("propagates native command failures", async () => {
    const failure = new Error("synthetic startup failure");
    invokeMock.mockRejectedValue(failure);
    await expect(setStartupEnabled(true)).rejects.toThrow("set_startup_enabled");
    expect(invokeMock).toHaveBeenCalledExactlyOnceWith("set_startup_enabled", { enabled: true });
  });
});
