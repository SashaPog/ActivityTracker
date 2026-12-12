import { call } from "./error";
import type { AfkThresholds, Settings } from "./generated";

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
