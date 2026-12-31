import type { DayStrip, Rail, Stretch } from "../api";
import { formatDuration } from "../format";
import { hourTicks, stripRects } from "./strip";
import { localTime } from "../clock";
import { topLabel } from "./top";

/** The least height of a note, so that two never overlap. */
export const NOTE_PX = 46;
const MIN_HEIGHT = 240;
const MAX_HEIGHT = 900;
const HOUR_MS = 3_600_000;

/** A block of the rail, in px from its top. */
interface Box {
  top: number;
  height: number;
}

export interface Note {
  /** The stretch it names, by its start. */
  start_ms: number;
  name: string;
  duration: string;
  /** "09:00 to 10:30". */
  times: string;
  top: number;
  /** The connector from the stretch to the note, as an SVG path. */
  line: string;
}

export interface RailLayout {
  height: number;
  hours: { top: number; label: string }[];
  states: (Box & { state: string })[];
  background: (Box & { watched: boolean })[];
  notes: Note[];
  /** Where "now" is, if it is on the rail. */
  nowTop: number | null;
}

/** The names a note shows: two, or one where two don't fit. */
export function stretchName(s: Stretch): string {
  const names = s.items.map((i) => topLabel(i));
  const two = names.slice(0, 2).join(", ");
  return two.length > 25 ? (names[0] ?? "") : two;
}

export const clockRange = (from: number, to: number) =>
  `${localTime(from)} to ${localTime(to)}`;

/**
 * The stretches that get a note: as many as fit the rail, the longest ones,
 * in the order of the day. So the rail never needs to scroll.
 */
function longest(stretches: readonly Stretch[], height: number): Stretch[] {
  const length = (s: Stretch) => s.end_ms - s.start_ms;
  return [...stretches]
    .sort((a, b) => length(b) - length(a))
    .slice(0, Math.floor(height / NOTE_PX))
    .sort((a, b) => a.start_ms - b.start_ms);
}

/**
 * Notes start beside their stretch and move down where the one above is in
 * the way, or up at the end where there is no room left.
 */
export function noteTops(wanted: readonly number[], height: number): number[] {
  const tops: number[] = [];
  wanted.forEach((y, i) => {
    tops.push(Math.max(y, i > 0 ? (tops[i - 1] ?? 0) + NOTE_PX : 0));
  });
  let limit = height - NOTE_PX;
  for (let i = tops.length - 1; i >= 0; i--) {
    tops[i] = Math.min(tops[i] ?? 0, limit);
    limit = (tops[i] ?? 0) - NOTE_PX;
  }
  return tops;
}

/** What the rail is drawn from. */
export interface RailInput {
  /** The day's strip, already fitted to the tracked span. */
  strip: DayStrip;
  rail: Rail;
  /** Room for the rail in px. */
  room: number;
  nowMs: number | null;
}

/** Where everything of a day's rail stands. */
export function railLayout(input: RailInput): RailLayout {
  const { strip, rail, nowMs } = input;
  const { from_ms, to_ms } = strip.range;
  const room = Math.min(Math.max(input.room, MIN_HEIGHT), MAX_HEIGHT);
  const height = room;
  const y = (t: number) =>
    ((Math.min(Math.max(t, from_ms), to_ms) - from_ms) / (to_ms - from_ms)) *
    height;
  const box = (start: number, end: number): Box => ({
    top: y(start),
    height: Math.max(1, y(end) - y(start)),
  });
  const step = to_ms - from_ms > 12 * HOUR_MS ? 2 : 1;
  return {
    height,
    hours: hourTicks(strip.range, step).map((t) => ({
      top: t.x * height,
      label: t.label,
    })),
    states: stripRects(strip)
      .filter((r) => r.state !== "away")
      .map((r) => ({ ...box(r.start_ms, r.end_ms), state: r.state })),
    background: rail.background.map((b) => ({
      ...box(b.start_ms, b.end_ms),
      watched: b.watched,
    })),
    notes: notesOf(longest(rail.stretches, height), y, height),
    nowTop: nowMs !== null && nowMs < to_ms ? y(nowMs) : null,
  };
}

function notesOf(
  stretches: readonly Stretch[],
  y: (t: number) => number,
  height: number,
): Note[] {
  const tops = noteTops(
    stretches.map((s) => y(s.start_ms)),
    height,
  );
  return stretches.map((s, i) => {
    const top = tops[i] ?? 0;
    const from = y(s.start_ms) + 2;
    const to = y(s.end_ms) - 2;
    const middle = top + 22;
    const leave = Math.min(Math.max(middle, from), to);
    return {
      start_ms: s.start_ms,
      name: stretchName(s),
      duration: formatDuration(s.end_ms - s.start_ms),
      times: clockRange(s.start_ms, s.end_ms),
      top,
      line: `M1 ${String(from)}V${String(to)}M1 ${String(leave)}L18 ${String(middle)}`,
    };
  });
}
