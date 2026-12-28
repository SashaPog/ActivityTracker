/** How many rows of a long list are shown at once; 0 is all of them. */
export const LIMITS = [10, 25, 50, 0] as const;

export function limited<T>(list: T[], limit: number): T[] {
  return limit === 0 ? list : list.slice(0, limit);
}

/** Whether any of the words holds the typed text, whatever the case. */
export function holds(typed: string, ...words: (string | null)[]): boolean {
  const wanted = typed.trim().toLowerCase();
  return words.some((w) => w?.toLowerCase().includes(wanted) ?? false);
}
