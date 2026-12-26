import type { Block } from "../api";
import type { DetailLevel } from "../shell/TopBar";

/** The detail levels of single blocks, over the dashboard's switch. */
export type BlockLevelMap = Partial<Record<Block, DetailLevel>>;

export const LEVEL_NAMES: Record<DetailLevel, string> = {
  compact: "Compact",
  detailed: "Detailed",
};

/** What is stored, without what is no level. */
export function storedLevels(stored: object): BlockLevelMap {
  const known = Object.entries(stored).filter(
    ([, level]) => typeof level === "string" && level in LEVEL_NAMES,
  );
  return Object.fromEntries(known);
}

/**
 * What a block shows: what a click opened, else what it is always shown as,
 * else the switch. `locked`: details are wanted and not yet let through, so
 * Compact is shown.
 */
export function shownLevel(
  wanted: DetailLevel,
  global: DetailLevel,
  allowed: boolean,
): { level: DetailLevel; locked: boolean } {
  // The switch itself asked for the PIN.
  const locked = wanted === "detailed" && global !== "detailed" && !allowed;
  return { level: locked ? "compact" : wanted, locked };
}

/**
 * What a click on a block's title does while the dashboard is in Compact:
 * opens the details, and from Detailed goes back (`undefined`).
 */
export function nextLevel(level: DetailLevel): DetailLevel | undefined {
  return level === "compact" ? "detailed" : undefined;
}
