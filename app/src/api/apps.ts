import { call } from "./error";
import type { AppInfo, AppKind, PassivePolicy } from "./generated";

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
