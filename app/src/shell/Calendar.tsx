import { useState } from "react";
import type { DayKey } from "../api";
import { containsDay, rangeLabel, shiftDay, type RangeKind } from "../range";
import { monthWeeks, sameMonth, type Week } from "./monthWeeks";
import { icons } from "./icons";
import { useDaysWithData } from "./useDaysWithData";
import "./calendar.css";

const WEEKDAYS = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

export interface CalendarProps {
  /** The range shown now, which is marked. */
  day: DayKey;
  kind: RangeKind;
  today: DayKey | null;
  /** Only a day can be picked (the Timeline). */
  daysOnly?: boolean;
  onPick: (day: DayKey, kind: RangeKind) => void;
}

/** One week: its number, which picks it whole, and its days. */
function WeekRow(
  props: CalendarProps & {
    week: Week;
    month: DayKey;
    used: Set<DayKey> | null;
  },
) {
  const { week, month, used, day, kind, today, daysOnly, onPick } = props;
  const future = (d: DayKey) => today !== null && d > today;
  const monday = week.days[0] ?? month;
  return (
    <tr>
      <th scope="row">
        <button
          type="button"
          className="cal-week"
          aria-label={`Week ${String(week.number)}`}
          disabled={daysOnly === true || future(monday)}
          onClick={() => {
            onPick(monday, "week");
          }}
        >
          W{week.number}
        </button>
      </th>
      {week.days.map((d) => (
        <td key={d}>
          <button
            type="button"
            className="cal-day"
            aria-label={rangeLabel(d, "day")}
            aria-pressed={containsDay(day, kind, d)}
            data-other={!sameMonth(d, month) || undefined}
            data-empty={
              (sameMonth(d, month) && used !== null && !used.has(d)) ||
              undefined
            }
            disabled={future(d)}
            onClick={() => {
              onPick(d, "day");
            }}
          >
            {Number(d.slice(8))}
          </button>
        </td>
      ))}
    </tr>
  );
}

/** The month's name, which picks it whole, between the arrows. */
function MonthBar(
  props: CalendarProps & {
    month: DayKey;
    onMonth: (month: DayKey) => void;
  },
) {
  const { month, onMonth, today, daysOnly, onPick } = props;
  const last = today !== null && containsDay(month, "month", today);
  return (
    <div className="cal-head">
      <button
        type="button"
        className="control icon"
        aria-label="Earlier month"
        onClick={() => {
          onMonth(shiftDay(month, "month", -1));
        }}
      >
        {icons.prev}
      </button>
      <button
        type="button"
        className="control"
        disabled={daysOnly}
        onClick={() => {
          onPick(month, "month");
        }}
      >
        {rangeLabel(month, "month")}
      </button>
      <button
        type="button"
        className="control icon"
        aria-label="Later month"
        disabled={last}
        onClick={() => {
          onMonth(shiftDay(month, "month", 1));
        }}
      >
        {icons.next}
      </button>
    </div>
  );
}

/** A month to pick a day from, or a week or the month whole (SPEC §9.1). */
export function Calendar(props: CalendarProps) {
  const [month, setMonth] = useState(props.day);
  const used = useDaysWithData(month);
  return (
    <div className="calendar" role="dialog" aria-label="Calendar">
      <MonthBar {...props} month={month} onMonth={setMonth} />
      <table>
        <thead>
          <tr>
            <td />
            {WEEKDAYS.map((w) => (
              <th key={w} scope="col">
                {w}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {monthWeeks(month).map((week) => (
            <WeekRow
              key={week.days[0]}
              {...props}
              week={week}
              month={month}
              used={used}
            />
          ))}
        </tbody>
      </table>
      <p>
        Dimmed days have no data.
        {!props.daysOnly &&
          " A week number or the month's name picks it whole."}
      </p>
    </div>
  );
}
