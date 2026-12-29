/** A repeatable random sequence, so the design looks the same every time. */
export function seeded(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export type Random = () => number;

export function between(r: Random, min: number, max: number): number {
  return min + Math.floor(r() * (max - min + 1));
}

/** The first items of a list are picked far more often than the last. */
export function favoured<T>(r: Random, list: readonly T[]): T {
  const at = Math.floor(r() ** 2.4 * list.length);
  return list[at];
}
