import { call } from "./error";

/** An app kind (`apps.kind`, SPEC §4.2): picks the dashboard block. */
export type AppKind = "app" | "browser" | "game" | "system";

/**
 * Sets an app's kind by hand; `null` hands it back to automatic detection
 * (browser list, game list, game library folders).
 */
export function appSetKind(id: number, kind: AppKind | null): Promise<void> {
  return call<undefined>("app_set_kind", { id, kind });
}
