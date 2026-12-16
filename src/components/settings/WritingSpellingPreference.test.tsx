import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import WritingSpellingPreference from "@/components/settings/WritingSpellingPreference";
import { listSpellingLanguages } from "@/lib/api/markdownApi";
import { getWritingSpellingPreference, setWritingSpellingPreference } from "@/lib/api/workspaceApi";

vi.mock("@/lib/api/markdownApi", () => ({ listSpellingLanguages: vi.fn() }));
vi.mock("@/lib/api/workspaceApi", () => ({
  getWritingSpellingPreference: vi.fn(),
  setWritingSpellingPreference: vi.fn(),
}));

describe("WritingSpellingPreference", () => {
  beforeEach(() => {
    vi.mocked(listSpellingLanguages).mockReset().mockResolvedValue(["de-DE", "en-US", "es-ES"]);
    vi.mocked(getWritingSpellingPreference).mockReset().mockResolvedValue(null);
    vi.mocked(setWritingSpellingPreference)
      .mockReset()
      .mockImplementation(async (_workspaceId, preference) => preference);
  });

  it("defaults to the interface language and saves an Off toggle with the selected tags", async () => {
    render(<WritingSpellingPreference workspaceId="workspace-1" />);

    const enabled = await screen.findByRole("checkbox", {
      name: "Check spelling in Markdown drafts",
    });
    expect(enabled).toBeChecked();
    expect(screen.getByLabelText("Primary writing language")).toHaveValue("en-US");

    fireEvent.click(enabled);
    await waitFor(() =>
      expect(setWritingSpellingPreference).toHaveBeenCalledWith("workspace-1", {
        enabled: false,
        primary: "en-US",
        additional: [],
      }),
    );
  });

  it("keeps a saved but missing dictionary visible and editable while Off", async () => {
    vi.mocked(getWritingSpellingPreference).mockResolvedValue({
      enabled: false,
      primary: "fr-FR",
      additional: [],
    });
    render(<WritingSpellingPreference workspaceId="workspace-1" />);

    expect(
      await screen.findByRole("checkbox", { name: "Check spelling in Markdown drafts" }),
    ).not.toBeChecked();
    expect(screen.getByLabelText("Primary writing language")).toHaveValue("fr-FR");
    expect(
      screen
        .getAllByRole("status")
        .some((status) => status.textContent?.includes("A saved dictionary is not installed")),
    ).toBe(true);
  });

  it("shows three removable dictionaries and does not add a fourth until one is removed", async () => {
    vi.mocked(listSpellingLanguages).mockResolvedValue([
      "de-DE",
      "en-US",
      "es-ES",
      "fr-FR",
      "it-IT",
    ]);
    vi.mocked(getWritingSpellingPreference).mockResolvedValue({
      enabled: true,
      primary: "en-US",
      additional: ["de-DE", "es-ES", "fr-FR"],
    });
    render(<WritingSpellingPreference workspaceId="workspace-1" />);

    expect(
      await screen.findByText(
        "You can choose up to three additional dictionaries. Remove one before adding another.",
      ),
    ).toBeTruthy();
    expect(screen.getByRole("button", { name: "Remove de-DE" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Remove es-ES" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Remove fr-FR" })).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: /it-IT/ }));
    expect(setWritingSpellingPreference).not.toHaveBeenCalled();

    fireEvent.click(screen.getByRole("button", { name: "Remove fr-FR" }));
    await waitFor(() =>
      expect(setWritingSpellingPreference).toHaveBeenLastCalledWith("workspace-1", {
        enabled: true,
        primary: "en-US",
        additional: ["de-DE", "es-ES"],
      }),
    );
    await waitFor(() => expect(screen.getByRole("button", { name: /it-IT/ })).toBeEnabled());
    expect(
      screen.queryByText(
        "You can choose up to three additional dictionaries. Remove one before adding another.",
      ),
    ).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: /it-IT/ }));
    await waitFor(() =>
      expect(setWritingSpellingPreference).toHaveBeenLastCalledWith("workspace-1", {
        enabled: true,
        primary: "en-US",
        additional: ["de-DE", "es-ES", "it-IT"],
      }),
    );
  });
});
