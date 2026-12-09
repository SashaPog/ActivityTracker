import { call } from "./error";

/** The settings the UI needs (SPEC §9.7); more keys arrive with Settings. */
export interface Settings {
  /** Hour (0–23) at which a day starts (SPEC §5.2). */
  day_start_hour: number;
}

export function settingsGet(): Promise<Settings> {
  return call<Settings>("settings_get");
}
