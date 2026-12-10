import type { Top, TopEntry, TopKey } from "../api";

/** One row of a block's top list (task 4.6). */
export interface TopRow {
  /** Stable React key. */
  id: string;
  label: string;
  /** Initial shown in the row's tile. */
  letter: string;
  usedMs: number;
  /** Bar length, % of the largest row (at least 2 when not empty). */
  pct: number;
}

/** A stable id for a top key. */
export function topKeyId(key: TopKey): string {
  switch (key.type) {
    case "app":
    case "alias":
      return `${key.type}:${String(key.id)}`;
    case "site":
      return `site:${key.domain}`;
    case "private":
    case "no_site":
      return key.type;
  }
}

/** What a top entry is called in the UI. */
export function topLabel(e: TopEntry): string {
  switch (e.key.type) {
    case "site":
      return e.key.domain === "(browser)" ? "Browser pages" : e.key.domain;
    case "no_site":
      return "No site data";
    case "private":
      return "Private time";
    case "app":
    case "alias":
      return e.name ?? e.exe_name ?? "Unknown";
  }
}

/**
 * The rows of a top list (at most `limit`) with bars scaled to the largest,
 * and how many entries are left out ("+ N more").
 */
export function topRows(
  top: Top | null | undefined,
  limit: number,
): { rows: TopRow[]; more: number } {
  if (!top) return { rows: [], more: 0 };
  const shown = top.entries.slice(0, limit);
  const max = Math.max(0, ...shown.map((e) => e.used_ms));
  const rows = shown.map((e) => {
    const label = topLabel(e);
    const pct =
      max > 0 && e.used_ms > 0
        ? Math.max(2, Math.round((e.used_ms / max) * 100))
        : 0;
    return {
      id: topKeyId(e.key),
      label,
      letter: label.replace(/^\(/, "").charAt(0).toUpperCase(),
      usedMs: e.used_ms,
      pct,
    };
  });
  return { rows, more: Math.max(0, top.total - shown.length) };
}
