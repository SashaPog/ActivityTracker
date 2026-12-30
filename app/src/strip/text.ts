import type { TimelinePiece } from "../api";
import { localTime } from "../dashboard/strip";
import { formatDuration, STATE_LABELS } from "../format";

export const pieceName = (p: TimelinePiece) =>
  p.kind === "nobody" ? STATE_LABELS[p.state] : p.name;

/** The window or page title, unless it only says the name again. */
export function pieceTitle(p: TimelinePiece): string | null {
  const same = p.title?.trim().toLowerCase() === pieceName(p).toLowerCase();
  return same ? null : p.title;
}

/** What played behind is not passive, whatever is stored with it. */
export const pieceState = (p: TimelinePiece) =>
  p.layer === "main" ? p.state : "background";

export const stateLabel = (p: TimelinePiece) =>
  p.layer === "main" ? STATE_LABELS[p.state] : "Background";

/** "09:00–09:20". */
export const pieceSpan = (p: TimelinePiece) =>
  `${localTime(p.start_ms)}–${localTime(p.end_ms)}`;

export const pieceLength = (p: TimelinePiece) =>
  formatDuration(p.end_ms - p.start_ms);
