/** Whether two setting values are the same, lists and maps by content. */
export const isSame = (a: unknown, b: unknown) =>
  JSON.stringify(a) === JSON.stringify(b);

/** The keys of `names` whose value is not the default. */
export function changedKeys<T extends object>(
  values: T,
  defaults: T,
  names: Partial<Record<keyof T, string>>,
): (keyof T)[] {
  return (Object.keys(names) as (keyof T)[]).filter(
    (key) => !isSame(values[key], defaults[key]),
  );
}

/** The defaults of `keys`, to be stored. */
export function defaultsOf<T extends object>(
  defaults: T,
  keys: (keyof T)[],
): Partial<T> {
  return Object.fromEntries(
    keys.map((key) => [key, defaults[key]]),
  ) as Partial<T>;
}
