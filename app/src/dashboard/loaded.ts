/** A stored result and the `untilMs` it was queried with. */
export interface Loaded<T> {
  value: T;
  untilMs: number | null;
}

/** `result` with the `untilMs` it was asked for; tells where its range ends. */
export function loadedWith<T extends { range: { to_ms: number } }>(
  result: Promise<T>,
  untilMs: number | null,
  rangeEnds: (toMs: number) => void,
): Promise<Loaded<T>> {
  return result.then((value) => {
    rangeEnds(value.range.to_ms);
    return { value, untilMs };
  });
}
