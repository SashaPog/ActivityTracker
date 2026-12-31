import type { Live, Timeline, TimelinePiece } from "../api";
import { sameWindow } from "../strip/stretches";
import { daysIn } from "./live";

/**
 * A live piece has no category yet: until it is stored it takes that of the
 * same app, site or alias before it, so that a strip does not change color.
 */
function categorized(piece: TimelinePiece, newestFirst: TimelinePiece[]) {
  const before = newestFirst.find((p) => sameWindow(p, piece));
  return before
    ? { ...piece, category: before.category, level: before.level }
    : piece;
}

/**
 * The stored pieces up to the settled point and the live ones after it, so
 * the newest seconds have their app too. The background layers are as stored.
 */
export function timelineWithLive(stored: Timeline, live: Live | null) {
  const fresh = daysIn(live, stored.range).flatMap((d) => d.pieces);
  if (live === null || fresh.length === 0) return stored;
  const settled = live.settled_ms;
  const main = stored.pieces
    .filter((p) => p.layer === "main" && p.start_ms < settled)
    .map((p) => (p.end_ms > settled ? { ...p, end_ms: settled } : p));
  const newestFirst = [...main].reverse();
  const behind = stored.pieces.filter((p) => p.layer !== "main");
  return {
    ...stored,
    pieces: [
      ...main,
      ...fresh.map((p) => categorized(p, newestFirst)),
      ...behind,
    ],
  };
}
