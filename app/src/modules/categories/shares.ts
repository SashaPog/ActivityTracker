import { percentShares } from "../../format";

/** A part of a whole, in its color. */
export interface Part {
  name: string;
  color: string;
  ms: number;
}

export interface Share extends Part {
  /** Whole percent; the shares add up to 100. */
  share: number;
  /** Where its arc starts, in percent. */
  from: number;
}

/** The parts with time, with their shares. */
export function shares(parts: Part[]): Share[] {
  const shown = parts.filter((p) => p.ms > 0);
  const percents = percentShares(shown.map((p) => p.ms));
  let from = 0;
  return shown.map((p, i) => {
    const share = percents[i] ?? 0;
    const placed = { ...p, share, from };
    from += share;
    return placed;
  });
}

/** The `most` largest parts, and the rest together as "Other". */
export function largest(parts: Part[], most: number): Part[] {
  const sorted = [...parts].sort((a, b) => b.ms - a.ms);
  if (sorted.length <= most) return sorted;
  const ms = sorted.slice(most).reduce((sum, p) => sum + p.ms, 0);
  const other = { name: "Other", color: "var(--faint)", ms };
  return [...sorted.slice(0, most), other];
}
