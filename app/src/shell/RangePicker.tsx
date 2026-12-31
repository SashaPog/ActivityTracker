import type { DayKey } from "../api";
import { isAtOrAfter, ownDays, type RangeKind } from "../range";
import { pickRange, type HeaderRange } from "./header";
import { OwnCalendar } from "./OwnCalendar";
import { usePopover } from "./usePopover";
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

/** Day, Week, Month, or Custom, which opens the calendar for its two ends. */
function Kinds(props: RangeActions & { range: HeaderRange }) {
  const { range, onKind } = props;
  const { open, box, close, toggle } = usePopover();
  const pick = pickRange(props);
  return (
    <span className="day-pick" ref={box}>
      <div className="segmented" role="group" aria-label="Range">
        {KINDS.map(({ kind, label }) => (
          <button
            key={kind}
            type="button"
            aria-pressed={kind === range.kind}
            onClick={() => {
              onKind(kind);
            }}
          >
            {label}
          </button>
        ))}
        <button
          type="button"
          aria-pressed={ownDays(range.kind) !== null}
          aria-haspopup="dialog"
          aria-expanded={open}
          title="Pick the first and the last day"
          onClick={toggle}
        >
          Custom
        </button>
      </div>
      {open && (
        <OwnCalendar
          {...range}
          onPick={(day, kind) => {
            close();
            pick(day, kind);
          }}
        />
      )}
    </span>
  );
}

/** Day, week or month, the arrows and "Today" (SPEC §9.1). */
export function RangePicker(
  props: RangeActions & {
    range: HeaderRange;
    /** Only days: no choice of week or month. */
    daysOnly?: boolean;
  },
) {
  const { range, onStep, onToday, daysOnly } = props;
  const { kind, day, today } = range;
  const atToday = today !== null && isAtOrAfter(day, kind, today);
  return (
    <>
      {!daysOnly && <Kinds {...props} />}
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
