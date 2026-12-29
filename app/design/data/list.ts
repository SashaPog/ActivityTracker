/** `list.at(-1)`, which the app's ES2020 does not have. */
export function last<T>(list: readonly T[]): T | undefined {
  return list[list.length - 1];
}
