import type { CategoryEntry } from "../../api";

/** The apps and sites with time at a level, the most of it first. */
export function atLevel(entries: CategoryEntry[], level: number) {
  return entries
    .map((entry) => ({ entry, ms: entry.level_ms[level] ?? 0 }))
    .filter((row) => row.ms > 0)
    .sort((a, b) => b.ms - a.ms);
}
