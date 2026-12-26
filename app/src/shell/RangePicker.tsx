import type { DayKey } from "../api";
import { isAtOrAfter, type RangeKind } from "../range";
import type { HeaderRange } from "./header";
import { icons } from "./icons";

const KINDS: { kind: RangeKind; label: string }[] = [
  { kind: "day", label: "Day" },
  { kind: "week", label: "Week" },
  { kind: "month", label: "Month" },
];

export interface RangeActions {
  onKind: (k: RangeKind) => void;
  /** Moves by one range: -1 for ◀, +1 for ▶. */
  onStep: (delta: -1 | 1) => void;
  onToday: () => void;
  /** Shows the day picked in the calendar. */
  onDay: (day: DayKey) => void;
}

/** Day, week or month, the arrows, a calendar for a day and "Today" (SPEC §9.1). */
export function RangePicker(
  props: RangeActions & {
    range: HeaderRange;
    /** Only days: no choice of week or month. */
    daysOnly?: boolean;
  },
) {
  const { range, onKind, onStep, onToday, onDay, daysOnly } = props;
  const { kind, day, today } = range;
  const atToday = today !== null && isAtOrAfter(day, kind, today);
  return (
    <>
      {!daysOnly && (
        <div className="segmented" role="group" aria-label="Range">
          {KINDS.map(({ kind: k, label }) => (
            <button
              key={k}
              type="button"
              aria-pressed={k === kind}
              onClick={() => {
                onKind(k);
              }}
            >
              {label}
            </button>
          ))}
        </div>
      )}
      <button
        type="button"
        className="control icon"
        aria-label={`Previous ${kind}`}
        onClick={() => {
          onStep(-1);
        }}
      >
        {icons.prev}
      </button>
      <button
        type="button"
        className="control icon"
        aria-label={`Next ${kind}`}
        disabled={atToday}
        onClick={() => {
          onStep(1);
        }}
      >
        {icons.next}
      </button>
      {kind === "day" && (
        <input
          type="date"
          className="control date"
          aria-label="Pick a day"
          value={day}
          max={today ?? undefined}
          onChange={(e) => {
            // Empty while the date is being typed or was cleared.
            if (e.target.value !== "") onDay(e.target.value);
          }}
        />
      )}
      <button
        type="button"
        className="control"
        disabled={atToday}
        onClick={onToday}
      >
        Today
      </button>
    </>
  );
}
