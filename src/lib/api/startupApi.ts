import { z } from "zod";
import { invoke } from "@/lib/tauri";

const startupStateSchema = z.enum(["enabled", "disabled", "unsupported"]);
export type StartupState = z.infer<typeof startupStateSchema>;

export async function getStartupState(): Promise<StartupState> {
  return startupStateSchema.parse(await invoke("get_startup_state"));
}

export async function setStartupEnabled(enabled: boolean): Promise<StartupState> {
  return startupStateSchema.parse(await invoke("set_startup_enabled", { enabled }));
}
