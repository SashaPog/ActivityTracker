import { call } from "./error";

/** Seconds (30–1800) without input before time is idle (SPEC §4.2). */
export interface AfkThresholds {
  /** Apps and the desktop. */
  default_s: number;
  browser_s: number;
  game_s: number;
}

/** The settings the UI needs (SPEC §9.7); more keys arrive with Settings. */
export interface Settings {
  /** Hour (0–23) at which a day starts (SPEC §5.2). */
  day_start_hour: number;
  /** Every dashboard duration shows seconds (task 4.10.1; default on). */
  show_seconds: boolean;
  /** Passive time ends this many hours (1–24) after the last input. */
  passive_cap_h: number;
  afk: AfkThresholds;
}

export function settingsGet(): Promise<Settings> {
  return call<Settings>("settings_get");
}

/** Settings → General → "Show seconds" on the dashboard. */
export function settingsSetShowSeconds(on: boolean): Promise<undefined> {
  return call<undefined>("settings_set_show_seconds", { on });
}

/** Settings → Tracking → "Passive limit", in hours (SPEC §4.2.1). */
export function settingsSetPassiveCap(hours: number): Promise<undefined> {
  return call<undefined>("settings_set_passive_cap", { hours });
}

/** Settings → Tracking → the AFK thresholds; in effect within 10 s. */
export function settingsSetAfk(afk: AfkThresholds): Promise<undefined> {
  return call<undefined>("settings_set_afk", { afk });
}
