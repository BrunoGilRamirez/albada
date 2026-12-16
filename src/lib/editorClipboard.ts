import { isTauri } from "@tauri-apps/api/core";

/** Clipboard values cross this adapter only after an explicit editor action. */
export async function readEditorClipboardText(): Promise<string> {
  if (isTauri()) {
    const clipboard = await import("@tauri-apps/plugin-clipboard-manager");
    return clipboard.readText();
  }
  if (!navigator.clipboard?.readText) throw new Error("Clipboard read is unavailable.");
  return navigator.clipboard.readText();
}

export async function writeEditorClipboardText(text: string): Promise<void> {
  if (isTauri()) {
    const clipboard = await import("@tauri-apps/plugin-clipboard-manager");
    await clipboard.writeText(text);
    return;
  }
  if (!navigator.clipboard?.writeText) throw new Error("Clipboard write is unavailable.");
  await navigator.clipboard.writeText(text);
}
