import type { Top, TopEntry } from "../api";
import { letterTile, type Tile, siteTile } from "../site/badge";
import { holds } from "../shell/lists";

/** One row of a block's top list (task 4.6). */
export interface TopRow {
  /** Stable React key. */
  id: string;
  label: string;
  /** Initial shown in the row's tile. */
  letter: string;
  /** The row's badge: site color, Private / Browser pages icon, or a grey
   * initial (task 4.6.2). */
  tile: Tile;
  usedMs: number;
  /** Bar length, % of the largest row (at least 2 when not empty). */
  pct: number;
}

/** The badge of a top entry (task 4.6.2). */
function topTile(e: TopEntry, letter: string): Tile {
  switch (e.key.type) {
    case "site":
      return siteTile(e.key.domain);
    case "private":
      return { kind: "private" };
    case "no_site":
    case "app":
    case "alias":
      return letterTile(topLabel(e), letter);
  }
}

/** Whether an extension reported any site in the range (task 5.9). */
export function hasSites(top: Top): boolean {
  return top.entries.some((e) => e.key.type === "site");
}

/** What a top entry is called in the UI. */
export function topLabel(
  e: Pick<TopEntry, "key" | "name"> & { exe_name?: string | null },
): string {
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
    const letter = label.replace(/^\(/, "").charAt(0).toUpperCase();
    return {
      id: e.id,
      label,
      letter,
      tile: topTile(e, letter),
      usedMs: e.used_ms,
      pct,
    };
  });
  return { rows, more: Math.max(0, top.total - shown.length) };
}

/** The entries a search finds, by what each is called. */
export function searched(top: Top, text: string): Top {
  if (text.trim() === "") return top;
  const entries = top.entries.filter((e) => holds(text, topLabel(e)));
  return { ...top, entries, total: entries.length };
}

/** The row with the most used time over several lists, or `null`. */
export function mostUsed(tops: readonly (Top | null)[]): TopRow | null {
  const rows = tops.flatMap((t) => topRows(t, 3).rows);
  return rows.reduce<TopRow | null>(
    (best, r) => (r.usedMs > (best?.usedMs ?? 0) ? r : best),
    null,
  );
}
