import { invoke } from "@tauri-apps/api/core";

/** Error shape returned by every command (SPEC §9.9). */
export interface CommandError {
  code: string;
  message: string;
}

/** Main-layer time for one (app, window title) pair. */
export interface TitleRow {
  /** Lowercase exe name; `null` means "Desktop" (no foreground window). */
  exe_name: string | null;
  /** `null` when the window title was empty. */
  title: string | null;
  duration_ms: number;
}

/** Time per (app, title) in `[fromMs, toMs)`, longest first. */
export function timeByTitle(fromMs: number, toMs: number): Promise<TitleRow[]> {
  return invoke<TitleRow[]>("time_by_title", { fromMs, toMs });
}
