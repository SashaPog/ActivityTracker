import type { TimelinePiece } from "../../api";
import { localTime } from "../../dashboard/strip";
import { formatDuration, STATE_LABELS } from "../../format";

export const pieceName = (p: TimelinePiece) =>
  p.kind === "nobody" ? STATE_LABELS[p.state] : p.name;

/** "Active · 09:00–09:20 · 20 min". */
export function pieceTime(p: TimelinePiece): string {
  const times = `${localTime(p.start_ms)}–${localTime(p.end_ms)}`;
  // What played behind is not passive, whatever is stored with it.
  const state = p.layer === "main" ? STATE_LABELS[p.state] : "Background";
  return `${state} · ${times} · ${formatDuration(p.end_ms - p.start_ms)}`;
}

/** What a bar's tooltip says, a line each. */
export function pieceLines(p: TimelinePiece): string[] {
  return [pieceName(p), p.title, p.url, pieceTime(p)].filter(
    (line): line is string => line !== null,
  );
}
