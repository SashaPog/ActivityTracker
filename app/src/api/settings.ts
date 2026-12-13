import { call } from "./error";
import type { Settings } from "./generated";

/** The AFK thresholds per app kind, in seconds (SPEC §4.2). */
export type AfkThresholds = Pick<
  Settings,
  "afk.default_s" | "afk.browser_s" | "afk.game_s"
>;

export function settingsGet(): Promise<Settings> {
  return call<Settings>("settings_get");
}

let last: Promise<unknown> = Promise.resolve();

/**
 * Stores these settings, all or none; they count at once. One call waits for
 * the one before, so that the last change always wins.
 */
export function settingsSet(changes: Partial<Settings>): Promise<undefined> {
  const done = last.then(() => call<undefined>("settings_set", { changes }));
  last = done.catch(() => undefined);
  return done;
}
