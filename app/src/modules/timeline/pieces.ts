import type { Category, TimelinePiece } from "../../api";
import { STATE_LABELS } from "../../format";
import type { Span } from "../../strip/span";

/** What the strips are colored by. */
export type ColorBy = "category" | "state";

export function colorOf(
  piece: TimelinePiece,
  by: ColorBy,
  categories: Category[],
): string {
  if (by === "state" && piece.layer !== "main")
    return "var(--state-background)";
  if (by === "state" || piece.kind === "nobody")
    return `var(--state-${piece.state})`;
  if (piece.kind === "private") return "var(--state-desktop)";
  const category = categories.find((c) => c.id === piece.category);
  return category?.color ?? "var(--track-strong)";
}

const labelOf = (piece: TimelinePiece, categories: Category[]) => {
  if (piece.kind === "nobody") return STATE_LABELS[piece.state];
  if (piece.kind === "private") return "Private time";
  const category = categories.find((c) => c.id === piece.category);
  return category?.name ?? "Uncategorized";
};

/** What the colors by category mean: a label and a color for each on show. */
export function categoryLegend(
  pieces: TimelinePiece[],
  categories: Category[],
): [string, string][] {
  const found = new Map<string, string>();
  // The categories first and in their order, then what has none.
  const order = (p: TimelinePiece) => {
    const at = categories.findIndex((c) => c.id === p.category);
    return at < 0 ? categories.length : at;
  };
  for (const piece of [...pieces].sort((a, b) => order(a) - order(b)))
    found.set(
      labelOf(piece, categories),
      colorOf(piece, "category", categories),
    );
  return [...found];
}

/** A bar of a strip: one piece, or several too fine to tell apart. */
export interface Bar {
  start_ms: number;
  end_ms: number;
  color: string;
  state: TimelinePiece["state"];
}

/** How many of the smallest gaps fit into the shown width. */
const FINENESS = 900;

/**
 * The bars of one layer's pieces in `span`: neighbours of one color and state
 * merge where the gap between them is too small to see at this zoom.
 */
export function bars(
  pieces: TimelinePiece[],
  span: Span,
  color: (piece: TimelinePiece) => string,
): Bar[] {
  const gap = (span.hi - span.lo) / FINENESS;
  const found: Bar[] = [];
  for (const piece of pieces) {
    if (piece.end_ms <= span.lo || piece.start_ms >= span.hi) continue;
    const next = { color: color(piece), state: piece.state };
    const last = found[found.length - 1] as Bar | undefined;
    if (
      last?.color === next.color &&
      last.state === next.state &&
      piece.start_ms - last.end_ms < gap
    )
      last.end_ms = piece.end_ms;
    else
      found.push({ start_ms: piece.start_ms, end_ms: piece.end_ms, ...next });
  }
  return found;
}

/** How long another window or a silence may be inside one stretch. */
const BREAK_MS = 60_000;

const sameWindow = (a: TimelinePiece, b: TimelinePiece) =>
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

/** From the first to the last time the PC was used, if it was. */
export function activeSpan(pieces: TimelinePiece[]): Span | null {
  const used = pieces.filter((p) => p.state !== "away");
  if (used.length === 0) return null;
  return {
    lo: Math.min(...used.map((p) => p.start_ms)),
    hi: Math.max(...used.map((p) => p.end_ms)),
  };
}

/**
 * A source that stops is still counted for some seconds. So much shared with
 * the next one is a hand-over, not two at once.
 */
const HANDOVER_MS = 10_000;

/** Whether `next` can follow `last` in one row of the timeline. */
const follows = (last: TimelinePiece, next: TimelinePiece) =>
  last.end_ms <= next.start_ms ||
  (last.end_ms - next.start_ms <= HANDOVER_MS && next.end_ms > last.end_ms);

/** Adds a piece to a row; what it takes over from ends where it begins. */
function follow(row: TimelinePiece[], next: TimelinePiece) {
  const last = row[row.length - 1];
  if (last.end_ms > next.start_ms)
    row[row.length - 1] = { ...last, end_ms: next.start_ms };
  row.push(next);
}

/**
 * The pieces of a background layer, in time order, split so that none in a
 * row overlap: a second row holds only what played at the same time as the
 * first. A source stays in its row while it goes on.
 */
export function rows(pieces: TimelinePiece[]): TimelinePiece[][] {
  const found: TimelinePiece[][] = [];
  for (const piece of pieces) {
    const free = found.filter((row) => follows(row[row.length - 1], piece));
    const goesOn = free.find((row) => {
      const last = row[row.length - 1];
      return sameWindow(last, piece) && piece.start_ms - last.end_ms < BREAK_MS;
    });
    const row = goesOn ?? (free.length > 0 ? free[0] : undefined);
    if (row) follow(row, piece);
    else found.push([piece]);
  }
  return found;
}
