import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import StartupPreference from "@/components/settings/StartupPreference";
import { getStartupState, setStartupEnabled } from "@/lib/api/startupApi";

vi.mock("@/lib/api/startupApi", () => ({
  getStartupState: vi.fn(),
  setStartupEnabled: vi.fn(),
}));

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

beforeEach(() => {
  vi.mocked(getStartupState).mockReset();
  vi.mocked(setStartupEnabled).mockReset();
});

afterEach(() => {
  vi.restoreAllMocks();
});

describe("StartupPreference", () => {
  it("shows loading state and then the checked preference", async () => {
    const request = deferred<"enabled" | "disabled" | "unsupported">();
    vi.mocked(getStartupState).mockReturnValue(request.promise);
    render(<StartupPreference />);

    expect(screen.getByRole("status")).toHaveTextContent("Checking Windows startup…");
    expect(screen.getByRole("checkbox", { name: /Start Albada/ })).toBeDisabled();

    request.resolve("enabled");
    await waitFor(() =>
      expect(screen.getByRole("checkbox", { name: /Start Albada/ })).toBeChecked(),
    );
  });

  it("keeps the setting a labeled native checkbox that can receive keyboard focus", async () => {
    vi.mocked(getStartupState).mockResolvedValue("disabled");
    render(<StartupPreference />);

    const checkbox = await screen.findByRole("checkbox", { name: /Start Albada/ });
    expect(checkbox).toHaveAttribute("type", "checkbox");
    expect(checkbox).toHaveAttribute("aria-describedby", "startup-preference-help");
    checkbox.focus();
    expect(document.activeElement).toBe(checkbox);
  });

  it.each([
    ["disabled", true, "enabled"],
    ["enabled", false, "disabled"],
  ] as const)(
    "changes %s to %s and uses the confirmed result",
    async (initial, enabled, result) => {
      vi.mocked(getStartupState).mockResolvedValue(initial);
      vi.mocked(setStartupEnabled).mockResolvedValue(result);
      render(<StartupPreference />);

      const checkbox = await screen.findByRole("checkbox", { name: /Start Albada/ });
      await waitFor(() => expect(checkbox).toBeEnabled());
      fireEvent.click(checkbox);

      await waitFor(() => expect(setStartupEnabled).toHaveBeenCalledExactlyOnceWith(enabled));
      await waitFor(() => expect(checkbox).toHaveProperty("checked", enabled));
    },
  );

  it("disables the checkbox and explains unsupported installations", async () => {
    vi.mocked(getStartupState).mockResolvedValue("unsupported");
    render(<StartupPreference />);

    expect(
      await screen.findByText("Startup is available in the installed Windows app."),
    ).toBeInTheDocument();
    expect(screen.getByRole("checkbox", { name: /Start Albada/ })).toBeDisabled();
    expect(setStartupEnabled).not.toHaveBeenCalled();
  });

  it("keeps retry available after a load failure", async () => {
    vi.mocked(getStartupState).mockRejectedValueOnce(new Error("offline"));
    render(<StartupPreference />);

    expect(await screen.findByRole("alert")).toHaveTextContent("Could not check Windows startup.");
    vi.mocked(getStartupState).mockResolvedValue("disabled");
    fireEvent.click(screen.getByRole("button", { name: "Retry" }));
    await waitFor(() => expect(screen.queryByRole("alert")).not.toBeInTheDocument());
    expect(screen.getByRole("checkbox", { name: /Start Albada/ })).toBeEnabled();
  });

  it("reloads state after an ambiguous save failure", async () => {
    vi.mocked(getStartupState).mockResolvedValueOnce("disabled").mockResolvedValueOnce("enabled");
    vi.mocked(setStartupEnabled).mockRejectedValue(new Error("response lost"));
    render(<StartupPreference />);

    const checkbox = await screen.findByRole("checkbox", { name: /Start Albada/ });
    fireEvent.click(checkbox);

    expect(await screen.findByRole("alert")).toHaveTextContent("Could not update Windows startup.");
    await waitFor(() => expect(checkbox).toBeChecked());
    expect(getStartupState).toHaveBeenCalledTimes(2);
  });

  it("uses a synchronous guard against double clicks", async () => {
    vi.mocked(getStartupState).mockResolvedValue("disabled");
    const mutation = deferred<"enabled" | "disabled" | "unsupported">();
    vi.mocked(setStartupEnabled).mockReturnValue(mutation.promise);
    render(<StartupPreference />);

    const checkbox = await screen.findByRole("checkbox", { name: /Start Albada/ });
    fireEvent.click(checkbox);
    fireEvent.click(checkbox);
    expect(setStartupEnabled).toHaveBeenCalledExactlyOnceWith(true);
    mutation.resolve("enabled");
  });

  it("ignores an old read that resolves after a successful save", async () => {
    const oldRead = deferred<"enabled" | "disabled" | "unsupported">();
    vi.mocked(getStartupState)
      .mockReturnValueOnce(oldRead.promise)
      .mockResolvedValueOnce("disabled");
    vi.mocked(setStartupEnabled).mockResolvedValue("enabled");
    render(<StartupPreference />);

    fireEvent(window, new Event("focus"));
    const checkbox = await screen.findByRole("checkbox", { name: /Start Albada/ });
    await waitFor(() => expect(checkbox).toBeEnabled());
    fireEvent.click(checkbox);
    await waitFor(() => expect(checkbox).toBeChecked());
    oldRead.resolve("disabled");
    await waitFor(() => expect(checkbox).toBeChecked());
  });
});
