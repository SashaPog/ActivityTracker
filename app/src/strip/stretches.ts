import type { TimelinePiece } from "../api";

/** How long another window or a silence may be inside one stretch. */
export const BREAK_MS = 60_000;

export const sameWindow = (a: TimelinePiece, b: TimelinePiece) =>
  a.kind === b.kind &&
  a.name === b.name &&
  a.value === b.value &&
  (a.kind !== "nobody" || a.state === b.state);

const length = (p: TimelinePiece) => p.end_ms - p.start_ms;

/**
 * The pieces of one layer joined into whole stretches of one app, site or
 * alias, whatever its titles and states did. Each is its longest piece with
 * the start and end of the whole.
 */
export function wholeStretches(pieces: TimelinePiece[]): TimelinePiece[] {
  const found: { longest: TimelinePiece; from: number; to: number }[] = [];
  for (const piece of pieces) {
    const last = found[found.length - 1];
    if (
      found.length > 0 &&
      sameWindow(last.longest, piece) &&
      piece.start_ms - last.to < BREAK_MS
    ) {
      last.to = piece.end_ms;
      if (length(piece) > length(last.longest)) last.longest = piece;
    } else
      found.push({ longest: piece, from: piece.start_ms, to: piece.end_ms });
  }
  return found.map((s) => ({ ...s.longest, start_ms: s.from, end_ms: s.to }));
}

/** `shown` as it is now: the stretch that is still going on gets longer. */
export function asOfNow(
  stretches: TimelinePiece[],
  shown: TimelinePiece | null,
): TimelinePiece | null {
  if (shown === null) return null;
  const now = stretches.find(
    (s) => s.start_ms === shown.start_ms && sameWindow(s, shown),
  );
  return now ?? shown;
}

/** Whether a piece reaches the end of what is recorded on its layer. */
export const goesOn = (piece: TimelinePiece, pieces: TimelinePiece[]) =>
  pieces.every((p) => p.layer !== piece.layer || p.end_ms <= piece.end_ms);

/** The stretch at `t`, or one that ends or starts within `slackMs` of it. */
export function stretchAt(
  stretches: TimelinePiece[],
  t: number,
  slackMs: number,
): TimelinePiece | undefined {
  return (
    stretches.find((s) => t >= s.start_ms && t < s.end_ms) ??
    stretches.find((s) => t >= s.start_ms - slackMs && t < s.end_ms + slackMs)
  );
}

/** The stretch one step from the shown one, or the first from either end. */
export function stepped(
  main: TimelinePiece[],
  shown: TimelinePiece | null,
  step: number,
): TimelinePiece | null {
  const index = shown
    ? main.findIndex((s) => s.start_ms === shown.start_ms)
    : -1;
  const from = index < 0 && step < 0 ? main.length : index;
  return main[Math.min(Math.max(from + step, 0), main.length - 1)] ?? null;
}

/** How close to a stretch the pointer still means it, as a part of the span. */
export const SLACK = 1 / 300;
