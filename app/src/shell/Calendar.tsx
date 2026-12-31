import type { DayKey } from "../api";
import { containsDay, rangeLabel, shiftDay, type RangeKind } from "../range";
import {
  monthEdge,
  monthName,
  sameMonth,
  weeksFrom,
  type Week,
} from "./monthWeeks";
import { icons } from "./icons";
import { useDaysWithData, type KnownDays } from "./useDaysWithData";
import { useMonthScroll, type MonthScroll } from "./useMonthScroll";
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

type Mark = "end" | "inside" | false;

interface GridProps {
  scroll: MonthScroll;
  today: DayKey | null;
  /** How a day is lit: a chosen one or an end, or between the ends. */
  mark: (day: DayKey) => Mark;
  onDay: (day: DayKey) => void;
  /** The mouse or the focus is on a day. */
  onOver?: (day: DayKey) => void;
  /** Picks a week by its number; without it the numbers only name them. */
  onWeek?: (monday: DayKey) => void;
}

const isFuture = (day: DayKey, today: DayKey | null) =>
  today !== null && day > today;

function WeekNumber({ week, today, onWeek }: GridProps & { week: Week }) {
  const monday = week.days[0] ?? "";
  if (!onWeek) return <span className="cal-week">W{week.number}</span>;
  return (
    <button
      type="button"
      className="cal-week"
      aria-label={`Week ${String(week.number)}`}
      disabled={isFuture(monday, today)}
      onClick={() => {
        onWeek(monday);
      }}
    >
      W{week.number}
    </button>
  );
}

function DayCell(props: GridProps & { day: DayKey; known: KnownDays }) {
  const { day, known, scroll, today, mark, onDay, onOver } = props;
  const lit = mark(day);
  const over = () => onOver?.(day);
  return (
    <td data-lit={lit || undefined} data-edge={monthEdge(day)}>
      <button
        type="button"
        className="cal-day"
        aria-label={rangeLabel(day, "day")}
        aria-pressed={lit !== false}
        aria-current={day === today ? "date" : undefined}
        data-other={!sameMonth(day, scroll.month) || undefined}
        data-empty={known.get(day) === false || undefined}
        disabled={isFuture(day, today)}
        onMouseEnter={over}
        onFocus={over}
        onClick={() => {
          onDay(day);
        }}
      >
        {day.endsWith("-01") && <small>{monthName(day)}</small>}
        {Number(day.slice(8))}
      </button>
    </td>
  );
}

/** The days by week; those without data are dimmed. */
export function DayGrid(props: GridProps) {
  const { top } = props.scroll;
  const known = useDaysWithData(top, shiftDay(top, "day", 41));
  return (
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
        {weeksFrom(top).map((week) => (
          <tr key={week.days[0]}>
            <th scope="row">
              <WeekNumber {...props} week={week} />
            </th>
            {week.days.map((day) => (
              <DayCell key={day} {...props} day={day} known={known} />
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/** The month's name between the arrows; with `onPick` it picks it whole. */
export function MonthBar(props: {
  scroll: MonthScroll;
  onPick?: (month: DayKey) => void;
}) {
  const { scroll, onPick } = props;
  const { month, turn, atEnd } = scroll;
  const name = rangeLabel(month, "month");
  return (
    <div className="cal-head">
      <button
        type="button"
        className="control icon"
        aria-label="Earlier month"
        onClick={() => {
          turn(-1);
        }}
      >
        {icons.prev}
      </button>
      {onPick ? (
        <button
          type="button"
          className="control"
          onClick={() => {
            onPick(month);
          }}
        >
          {name}
        </button>
      ) : (
        <span>{name}</span>
      )}
      <button
        type="button"
        className="control icon"
        aria-label="Later month"
        disabled={atEnd}
        onClick={() => {
          turn(1);
        }}
      >
        {icons.next}
      </button>
    </div>
  );
}

/** A month to pick a day from, or a week or the month whole (SPEC §9.1). */
export function Calendar(props: CalendarProps) {
  const { day, kind, today, daysOnly = false, onPick } = props;
  const { box, scroll } = useMonthScroll(day, today);
  const pick = (picked: RangeKind) => (d: DayKey) => {
    onPick(d, picked);
  };
  return (
    <div className="calendar" role="dialog" aria-label="Calendar" ref={box}>
      <MonthBar scroll={scroll} onPick={daysOnly ? undefined : pick("month")} />
      <DayGrid
        scroll={scroll}
        today={today}
        mark={(d) => containsDay(day, kind, d) && "end"}
        onDay={pick("day")}
        onWeek={daysOnly ? undefined : pick("week")}
      />
      <p>
        Dimmed days have no data.
        {!daysOnly && " A week number or the month's name picks it whole."}
      </p>
    </div>
  );
}
