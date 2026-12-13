import { call, change } from "./error";
import type { Settings } from "./generated";

/** The AFK thresholds per app kind, in seconds (SPEC §4.2). */
export type AfkThresholds = Pick<
  Settings,
  "afk.default_s" | "afk.browser_s" | "afk.game_s"
>;

export function settingsGet(): Promise<Settings> {
  return call<Settings>("settings_get");
}

/** Stores these settings, all or none; they count at once. */
export function settingsSet(changes: Partial<Settings>): Promise<undefined> {
  return change("settings_set", { changes });
}
