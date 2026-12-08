import { invoke } from "@tauri-apps/api/core";

/** Error shape returned by every command (SPEC §9.9). */
export interface CommandError {
  code: string;
  message: string;
}

/** Segment state (SPEC §4.1). */
export type SegmentState = "active" | "passive" | "afk" | "away";

/** Main-layer time for one (app, window title, state) triple. */
export interface TitleRow {
  /** Lowercase exe name; `null` means "Desktop" (no foreground window) or an away segment. */
  exe_name: string | null;
  /** `null` when the window title was empty. */
  title: string | null;
  state: SegmentState;
  duration_ms: number;
}

/** Main-layer time in one state. */
export interface StateRow {
  state: SegmentState;
  duration_ms: number;
}

/** Time per (app, title, state) in `[fromMs, toMs)`, longest first. */
export function timeByTitle(fromMs: number, toMs: number): Promise<TitleRow[]> {
  return invoke<TitleRow[]>("time_by_title", { fromMs, toMs });
}

/** Time per state in `[fromMs, toMs)`, ordered active, passive, afk, away; empty states omitted. */
export function timeByState(fromMs: number, toMs: number): Promise<StateRow[]> {
  return invoke<StateRow[]>("time_by_state", { fromMs, toMs });
}
