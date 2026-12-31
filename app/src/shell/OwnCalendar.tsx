import { useState } from "react";
import type { DayKey } from "../api";
import { ownRange, rangeDays, rangeLabel, type RangeKind } from "../range";
import { DayGrid, MonthBar, type CalendarProps } from "./Calendar";
import { useMonthScroll } from "./useMonthScroll";

const LAST = [7, 14, 30, 90];

/** The two ends: what is chosen, and which one the next click sets. */
function Ends({ first, last }: { first: DayKey; last: DayKey | null }) {
  const ends = [
    ["First day", first],
    ["Last day", last],
  ] as const;
  return (
    <div className="cal-ends" aria-live="polite">
      {ends.map(([name, day]) => (
        <div key={name} data-next={day === null || undefined}>
          <span>{name}</span>
          <b>{day === null ? "Click a day" : rangeLabel(day, "day")}</b>
        </div>
      ))}
    </div>
  );
}

/** "Last 7 days" and longer, ending today. */
function Quick(props: {
  today: DayKey;
  onPick: (day: DayKey, kind: RangeKind) => void;
}) {
  return (
    <div className="cal-quick" role="group" aria-label="Last days">
      <span>Last</span>
      {LAST.map((n) => (
        <button
          key={n}
          type="button"
          className="control"
          aria-label={`Last ${String(n)} days`}
          onClick={() => {
            props.onPick(props.today, `${n} days`);
          }}
        >
          {n}
        </button>
      ))}
      <span>days</span>
    </div>
  );
}

/**
 * The user's own period (Custom, SPEC §9.1): the first click is one end, the
 * second the other, in any order; the days between light up on the way.
 */
export function OwnCalendar({ day, kind, today, onPick }: CalendarProps) {
  const { box, scroll } = useMonthScroll(day, today);
  const [from, setFrom] = useState<DayKey | null>(null);
  const [over, setOver] = useState(day);
  const [shown, end] = from === null ? [kind, day] : ownRange(from, over);
  const days = rangeDays(end, shown).filter(
    (d) => today === null || d <= today,
  );
  const first = days[0] ?? day;
  const last = days[days.length - 1] ?? day;
  const mark = (d: DayKey) => {
    if (d === first || d === last) return "end";
    return days.includes(d) && "inside";
  };
  const choose = (picked: DayKey) => {
    setOver(picked);
    if (from === null) {
      setFrom(picked);
      return;
    }
    const [own, to] = ownRange(from, picked);
    onPick(to, own);
  };
  return (
    <div
      className="calendar own"
      role="dialog"
      aria-label="Custom period"
      ref={box}
    >
      <Ends first={from ?? first} last={from === null ? last : null} />
      <MonthBar scroll={scroll} />
      <DayGrid
        scroll={scroll}
        today={today}
        mark={mark}
        onDay={choose}
        onOver={setOver}
      />
      {today !== null && <Quick today={today} onPick={onPick} />}
    </div>
  );
}
