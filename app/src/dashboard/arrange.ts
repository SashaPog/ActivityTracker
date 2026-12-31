import type { DashboardArea } from "../shell/manifest";

/** The parts of the dashboard that can change places. */
export type Section = Exclude<DashboardArea, "summary">;

/** Classic; there the categories stand beside the summary. */
const CLASSIC: Section[] = ["timeline", "blocks", "detail", "after"];
/** Ledger has the day on its left instead of the timeline. */
const LEDGER: Section[] = ["blocks", "detail", "categories", "after"];

export const sectionsOf = (ledger: boolean) =>
  (ledger ? LEDGER : CLASSIC).map((id) => ({ id }));

/** Ledger's own order of the blocks (SPEC §9.2). */
const LEDGER_BLOCKS = ["browser", "apps", "games"];

/**
 * `items` in the user's `order`. One the order does not name (a new block,
 * or of the other design) keeps the place it has by default. `ledger` is the
 * section in Ledger, whose blocks have an order of their own.
 */
export function arranged<T extends { id: string }>(
  items: readonly T[],
  order: readonly string[],
  ledger?: Section,
): T[] {
  const usual = ledger === "blocks" ? byList(items, LEDGER_BLOCKS) : items;
  const out = byList(
    usual.filter((x) => order.includes(x.id)),
    order,
  );
  usual.forEach((x, i) => {
    if (!order.includes(x.id)) out.splice(i, 0, x);
  });
  return out;
}

const byList = <T extends { id: string }>(
  items: readonly T[],
  list: readonly string[],
): T[] => [...items].sort((a, b) => list.indexOf(a.id) - list.indexOf(b.id));

/** `order` after `id` moved one place among `shown`, its neighbours. */
export function moved(
  order: readonly string[],
  shown: readonly { id: string }[],
  id: string,
  by: -1 | 1,
): string[] {
  const ids = shown.map((x) => x.id);
  const from = ids.indexOf(id);
  const to = from + by;
  if (from < 0 || to < 0 || to >= ids.length) return [...order];
  ids[from] = ids[to];
  ids[to] = id;
  return [...order.filter((x) => !ids.includes(x)), ...ids];
}
