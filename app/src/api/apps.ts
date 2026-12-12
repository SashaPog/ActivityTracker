import { call } from "./error";

/** An app kind (`apps.kind`, SPEC §4.2): picks the dashboard block. */
export type AppKind = "app" | "browser" | "game" | "system";

/** Which passive signals count in an app (SPEC §4.2). */
export type PassivePolicy = "all" | "mic_only" | "none";

/** A seen app with its tracking settings (Settings → Tracking). */
export interface AppInfo {
  id: number;
  name: string;
  exe_name: string;
  kind: AppKind;
  /** The kind was set by hand. */
  kind_manual: boolean;
  /** What automatic detection gives. */
  auto_kind: AppKind;
  /** Its own AFK threshold and policy; `null` uses the defaults below. */
  threshold_s: number | null;
  policy: PassivePolicy | null;
  /** What its kind gives. */
  default_threshold_s: number;
  default_policy: PassivePolicy;
}

/** Every seen app, the most used of the last 30 days first. */
export function appsList(): Promise<AppInfo[]> {
  return call<AppInfo[]>("apps_list");
}

/**
 * Sets an app's kind by hand; `null` hands it back to automatic detection
 * (browser list, game list, game library folders).
 */
export function appSetKind(id: number, kind: AppKind | null): Promise<void> {
  return call<undefined>("app_set_kind", { id, kind });
}

/** Sets an app's own threshold (30–1800 s) and policy; `null` inherits. */
export function appUpdate(
  id: number,
  thresholdS: number | null,
  policy: PassivePolicy | null,
): Promise<void> {
  return call<undefined>("app_update", { id, thresholdS, policy });
}
