import type { Detail, DetailEntry, TopKey } from "../api";

/** Rows shown per Detailed list, and added by each "show more" (task 4.9). */
export const DETAIL_PAGE = 20;

/**
 * Whether a top entry opens to its children in Detailed (SPEC §9.2): sites
 * to their pages/videos, apps and "No site data" to window titles. Alias
 * and private time have nothing stored below them.
 */
export function expandable(key: TopKey): boolean {
  switch (key.type) {
    case "site":
    case "no_site":
    case "app":
      return true;
    case "alias":
    case "private":
      return false;
  }
}

/** One page/video or window title row. */
export interface DetailRow {
  /** Stable React key. */
  id: string;
  label: string;
  /** Hover text: the title and, for pages, the URL. */
  hint: string;
  /** No title was stored (shown muted). */
  untitled: boolean;
  usedMs: number;
  /** Bar length, % of the largest row (at least 2 when not empty). */
  pct: number;
}

/** What a page or window title row is called. */
function detailLabel(e: DetailEntry): string {
  return e.title ?? e.url ?? "No title";
}

/** The rows of a detail list with bars scaled to the largest. */
export function detailRows(detail: Detail | null): DetailRow[] {
  if (!detail) return [];
  const max = Math.max(0, ...detail.entries.map((e) => e.used_ms));
  return detail.entries.map((e, i) => {
    const label = detailLabel(e);
    return {
      id: `${String(i)}:${e.url ?? ""}:${e.title ?? ""}`,
      label,
      hint: e.url && e.title ? `${e.title}\n${e.url}` : label,
      untitled: e.title === null && e.url === null,
      usedMs: e.used_ms,
      pct: barPct(e.used_ms, max),
    };
  });
}

/** A page or title used less than this is short. */
const SHORT_MS = 10_000;

/**
 * The rows to show and the short ones to fold into one "Other" row (task
 * F.1.14): only when at least two are short and at least one is not, so that
 * folding always makes the list shorter and never empties it. `keep` rows
 * (the page in front) stay.
 */
export function foldShort(
  rows: DetailRow[],
  keep: (row: DetailRow, index: number) => boolean,
): { shown: DetailRow[]; folded: DetailRow[] } {
  const short = (r: DetailRow, i: number) => r.usedMs < SHORT_MS && !keep(r, i);
  const folded = rows.filter(short);
  if (folded.length < 2 || folded.length === rows.length) {
    return { shown: rows, folded: [] };
  }
  return { shown: rows.filter((r, i) => !short(r, i)), folded };
}

/** A bar's length in % of `max`, at least 2 when not empty. */
function barPct(ms: number, max: number): number {
  return max > 0 && ms > 0 ? Math.max(2, Math.round((ms / max) * 100)) : 0;
}

/** How many more rows "show more" adds, or 0 when all are shown. */
export function moreCount(shown: number, total: number): number {
  return Math.max(0, Math.min(DETAIL_PAGE, total - shown));
}
