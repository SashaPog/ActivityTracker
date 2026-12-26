import type { Category, TimelinePiece } from "../../api";
import type { Span } from "./span";

/** What the strips are colored by. */
export type ColorBy = "category" | "state";

export function colorOf(
  piece: TimelinePiece,
  by: ColorBy,
  categories: Category[],
): string {
  if (by === "state" || piece.kind === "nobody")
    return `var(--state-${piece.state})`;
  if (piece.kind === "private") return "var(--state-desktop)";
  const category = categories.find((c) => c.id === piece.category);
  return category?.color ?? "var(--track-strong)";
}

/** A bar of a strip: one piece, or several too fine to tell apart. */
export interface Bar {
  start_ms: number;
  end_ms: number;
  color: string;
  state: TimelinePiece["state"];
  /** The longest piece in it: what a click opens. */
  piece: TimelinePiece;
}

/** How many of the smallest gaps fit into the shown width. */
const FINENESS = 900;

const length = (p: TimelinePiece) => p.end_ms - p.start_ms;

/** Whether a piece of the PC in use lies in `span`. */
const drawn = (p: TimelinePiece, span: Span) =>
  p.end_ms > span.lo &&
  p.start_ms < span.hi &&
  p.state !== "away" &&
  p.state !== "desktop";

/**
 * The bars of the pieces in `span`: neighbours of one color and state merge
 * where the gap between them is too small to see at this zoom. Away and
 * desktop time is a gap.
 */
export function bars(
  pieces: TimelinePiece[],
  span: Span,
  color: (piece: TimelinePiece) => string,
): Bar[] {
  const gap = (span.hi - span.lo) / FINENESS;
  const found: Bar[] = [];
  for (const piece of pieces) {
    if (!drawn(piece, span)) continue;
    const next = { color: color(piece), state: piece.state, piece };
    const last = found[found.length - 1] as Bar | undefined;
    if (
      last?.color === next.color &&
      last.state === next.state &&
      piece.start_ms - last.end_ms < gap
    ) {
      last.end_ms = piece.end_ms;
      if (length(piece) > length(last.piece)) last.piece = piece;
    } else {
      found.push({
        start_ms: piece.start_ms,
        end_ms: piece.end_ms,
        ...next,
      });
    }
  }
  return found;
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
