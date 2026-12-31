import { call, change } from "./error";
import type { Settings } from "./generated";

/** The AFK thresholds per app kind, in seconds (SPEC §4.2). */
export type AfkThresholds = Pick<
  Settings,
  "afk.default_s" | "afk.browser_s" | "afk.game_s"
>;

export function settingsGet(): Promise<Settings> {
  return call("settings_get");
}

/** What each setting is after a new install. */
export function settingsDefaults(): Promise<Settings> {
  return call("settings_defaults");
}

/** Whether Windows shows the time of day with 24 hours. */
export function windowsClock24h(): Promise<boolean> {
  return call("windows_clock_24h");
}

/** Stores these settings, all or none; they count at once. */
export function settingsSet(changes: Partial<Settings>): Promise<void> {
  return change("settings_set", { changes });
}
