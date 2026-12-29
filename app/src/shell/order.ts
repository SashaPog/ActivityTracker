/** How a list of what happened is ordered. */
export type Order = "newest" | "oldest" | "longest" | "shortest";

export const ORDERS: readonly (readonly [Order, string])[] = [
  ["newest", "Newest first"],
  ["oldest", "Oldest first"],
  ["longest", "Longest first"],
  ["shortest", "Shortest first"],
];

/** A sum over many days has no time of its own to go by. */
export const LENGTH_ORDERS = ORDERS.slice(2);

type Timed = { start_ms: number; ms: number };

const BY: Record<Order, (a: Timed, b: Timed) => number> = {
  newest: (a, b) => b.start_ms - a.start_ms,
  oldest: (a, b) => a.start_ms - b.start_ms,
  longest: (a, b) => b.ms - a.ms,
  shortest: (a, b) => a.ms - b.ms,
};

/** A sorted copy. */
export function ordered<T extends Timed>(
  items: readonly T[],
  order: Order,
): T[] {
  return [...items].sort(BY[order]);
}

export const byTime = (order: Order) =>
  order === "newest" || order === "oldest";
