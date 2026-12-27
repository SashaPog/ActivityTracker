import type { AppInfo, AppKind, PassiveSignals } from "../api";

/** The allowed AFK thresholds, in seconds (SPEC §4.2). */
export const MIN_AFK_S = 30;
export const MAX_AFK_S = 1800;

export const KIND_LABELS: Record<AppKind, string> = {
  app: "App",
  browser: "Browser",
  game: "Game",
  system: "System",
};

/** The signals in the order they are ticked, with their names. */
export const SIGNALS: [keyof PassiveSignals, string][] = [
  ["sound", "Sound"],
  ["video", "Video"],
  ["fullscreen", "Fullscreen"],
  ["mic", "Mic"],
];

/**
 * A typed threshold as whole seconds, moved into 30–1800; `null` when the
 * field is empty or not a number.
 */
export function parseAfkSeconds(text: string): number | null {
  const value = Number(text);
  if (text.trim() === "" || !Number.isFinite(value)) return null;
  return Math.min(MAX_AFK_S, Math.max(MIN_AFK_S, Math.round(value)));
}

/** The user changed something about this app. */
export function isCustomized(app: AppInfo): boolean {
  return app.kind_manual || app.threshold_s !== null || app.signals !== null;
}

/** The apps whose name or exe contains `query`, in the given order. */
export function filterApps(apps: AppInfo[], query: string): AppInfo[] {
  const q = query.trim().toLowerCase();
  if (q === "") return apps;
  return apps.filter(
    (a) => a.name.toLowerCase().includes(q) || a.exe_name.includes(q),
  );
}
