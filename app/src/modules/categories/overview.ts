import type {
  CategoriesOverview,
  CategoriesPage,
  CategoryDay,
  CategoryEntry,
} from "../../api";
import type { Picked } from "./entries";
import { NEW_RULE, toDraft } from "./rules";
import { categoryName, childrenOf, family } from "./tree";

/** A top-level category, or what has none, or "Private time". */
export type CardKey = number | "none" | "private";

export interface Card {
  key: CardKey;
  name: string;
  /** The category's color; the other two have none of their own. */
  color: string | null;
  ms: number;
}

/** The time of a card in a range or in one day of it. */
export function cardMs(
  of: CategoriesOverview | CategoryDay,
  key: CardKey,
): number {
  if (key === "none") return of.uncategorized_ms;
  if (key === "private") return of.private_ms;
  return of.categories.find((c) => c.id === key)?.total_ms ?? 0;
}

/** The cards, the most time first; the last two only with time. */
export function cards(
  page: CategoriesPage,
  overview: CategoriesOverview,
): Card[] {
  const roots: Card[] = childrenOf(page.categories, null).map((c) => ({
    key: c.id,
    name: c.name,
    color: c.color,
    ms: cardMs(overview, c.id),
  }));
  const extra = (["none", "private"] as const).map((key) => ({
    key,
    name: key === "none" ? "Uncategorized" : "Private time",
    color: null,
    ms: cardMs(overview, key),
  }));
  return [...roots, ...extra.filter((c) => c.ms > 0)].sort(
    (a, b) => b.ms - a.ms,
  );
}

/** What one category itself holds, under its name. */
export interface Group {
  id: CardKey;
  name: string;
  color: string | null;
  /** Its own time, without its sub-categories'. */
  ms: number;
  entries: CategoryEntry[];
}

const cardOf = (e: CategoryEntry): CardKey =>
  e.kind === "private" ? "private" : (e.category ?? "none");

function ownGroup(
  page: CategoriesPage,
  overview: CategoriesOverview,
  id: CardKey,
): Group {
  const entries = overview.entries.filter((e) => cardOf(e) === id);
  const category = page.categories.find((c) => c.id === id);
  const counted = overview.categories.find((c) => c.id === id);
  return {
    id,
    name:
      id === "private"
        ? "Private time"
        : categoryName(page.categories, id === "none" ? null : id),
    color: category?.color ?? null,
    ms: typeof id === "number" ? (counted?.own_ms ?? 0) : cardMs(overview, id),
    entries,
  };
}

/**
 * The entries of a card by category: its own, then each sub-category's, those
 * without time too. The card's own group only when it holds something or is
 * the only one.
 */
export function groups(
  page: CategoriesPage,
  overview: CategoriesOverview,
  key: CardKey,
): Group[] {
  const ids: CardKey[] =
    typeof key === "number" ? family(page.categories, key) : [key];
  return ids
    .map((id) => ownGroup(page, overview, id))
    .filter((g) => g.id !== key || ids.length === 1 || g.entries.length > 0);
}

/** The names of the entries of a card with the most time. */
export function topNames(found: Group[], count: number): string[] {
  return found
    .flatMap((g) => g.entries)
    .sort((a, b) => b.ms - a.ms)
    .slice(0, count)
    .map((e) => e.name);
}

/** "Move…": the entry's own rule to change, or a new one for it. */
export function moveDraft(
  page: CategoriesPage,
  picked: Picked,
  category: number | null,
) {
  const own = page.rules.find(
    (r) =>
      r.match_type === picked.match_type &&
      r.pattern.toLowerCase() === picked.pattern.toLowerCase() &&
      r.title_contains === null,
  );
  return own === undefined
    ? { ...NEW_RULE, ...picked, category }
    : toDraft(own);
}

/** The kinds an entry can be of, with their words; private time has none. */
export const KINDS = [
  ["app", "Apps", "app"],
  ["game", "Games", "game"],
  ["site", "Sites", "site"],
  ["alias", "Aliases", "alias"],
] as const;

export type Kind = (typeof KINDS)[number][0] | "private";

export function kindOf(entry: CategoryEntry): Kind {
  return entry.game ? "game" : entry.kind;
}

/** "3 apps · 1 game · 5 sites". */
export function kindCounts(entries: CategoryEntry[]): string {
  return KINDS.flatMap(([kind, many, one]) => {
    const count = entries.filter((e) => kindOf(e) === kind).length;
    if (count === 0) return [];
    return `${String(count)} ${count === 1 ? one : many.toLowerCase()}`;
  }).join(" · ");
}
