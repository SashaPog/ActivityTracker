import type { TimelinePiece } from "../../api";
import { pieceName } from "../../strip/text";

/** What the Day book puts into one row. */
export type Grouping = "category" | "app" | "window";

/** Pieces of one key in a row. */
export interface Stretch {
  start_ms: number;
  end_ms: number;
  name: string;
  /** Used time; the gaps between its pieces are not in it. */
  ms: number;
  /** The longest piece: what a click opens. */
  piece: TimelinePiece;
}

export type NameOf = (piece: TimelinePiece) => string;

const length = (p: TimelinePiece) => p.end_ms - p.start_ms;

function lengthen(stretch: Stretch, piece: TimelinePiece) {
  stretch.end_ms = piece.end_ms;
  stretch.ms += length(piece);
  if (length(piece) > length(stretch.piece)) stretch.piece = piece;
}

/** How long the PC may be silent within one stretch. */
const BREAK_MS = 5 * 60_000;

/** The pieces of the main layer, merged while `name` stays the same. */
export function stretches(pieces: TimelinePiece[], name: NameOf): Stretch[] {
  const found: Stretch[] = [];
  for (const piece of pieces) {
    if (piece.layer !== "main") continue;
    const next = piece.state === "away" ? "Away" : name(piece);
    const last = found[found.length - 1] as Stretch | undefined;
    if (last?.name === next && piece.start_ms - last.end_ms < BREAK_MS)
      lengthen(last, piece);
    else
      found.push({
        start_ms: piece.start_ms,
        end_ms: piece.end_ms,
        name: next,
        ms: length(piece),
        piece,
      });
  }
  return found;
}

export function nameOf(grouping: Grouping, category: NameOf): NameOf {
  if (grouping === "category") return category;
  if (grouping === "app") return pieceName;
  return (p) => (p.title ? `${pieceName(p)} — ${p.title}` : pieceName(p));
}

export interface Part {
  name: string;
  /** Used time of its stretches. */
  ms: number;
  stretches: Stretch[];
}

const PARTS = ["Morning", "Afternoon", "Evening"];
const NOON = 12;
const SIX = 18;

/** Which part of the day an instant is in; after midnight is evening. */
function partOf(t: number, dayStart: number): number {
  const at = new Date(t);
  if (at.getDate() !== new Date(dayStart).getDate()) return 2;
  const hour = at.getHours();
  if (hour < NOON) return 0;
  return hour < SIX ? 1 : 2;
}

/** A stretch counts where it starts (SPEC §9.3). */
export function parts(found: Stretch[], dayStart: number): Part[] {
  return PARTS.map((name, i) => {
    const own = found.filter((s) => partOf(s.start_ms, dayStart) === i);
    const used = own.filter((s) => s.piece.state !== "away");
    return {
      name,
      ms: used.reduce((sum, s) => sum + s.ms, 0),
      stretches: own,
    };
  }).filter((p) => p.stretches.length > 0);
}
