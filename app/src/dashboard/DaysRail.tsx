import type { DayKey, DayTotals } from "../api";
import { formatDuration } from "../format";
import { daysQuery } from "./cardQueries";
import { ListLoading, useCard, useDashboardView } from "./DashboardView";
import { MoreList } from "../shell/MoreList";
import { StateBar } from "./StateBar";
import { usedParts } from "./summary";

/** "Mon" and "Dec 21" of a day (a calendar date, so read as UTC). */
function dayName(day: DayKey): [string, string] {
  const date = new Date(`${day}T00:00:00Z`);
  const format = (options: Intl.DateTimeFormatOptions) =>
    new Intl.DateTimeFormat(undefined, { ...options, timeZone: "UTC" }).format(
      date,
    );
  return [
    format({ weekday: "short" }),
    format({ month: "short", day: "numeric" }),
  ];
}

function DayRow({
  day,
  max,
  onOpen,
}: {
  day: DayTotals;
  max: number;
  onOpen: (day: DayKey) => void;
}) {
  const [weekday, date] = dayName(day.day);
  const { seconds } = useDashboardView();
  return (
    <li>
      <button
        type="button"
        disabled={day.used_ms === 0}
        onClick={() => {
          onOpen(day.day);
        }}
      >
        <b>
          {weekday} <span>{date}</span>
        </b>
        <span>
          {day.used_ms > 0
            ? formatDuration(day.used_ms, { seconds })
            : "no data"}
        </span>
        <span
          className="days-bar"
          style={{ width: `${String((day.used_ms / max) * 100)}%` }}
        >
          <StateBar thin parts={usedParts(day)} />
        </span>
      </button>
    </li>
  );
}

/** The latest days listed; a longer period has the rest in a window. */
const SHOWN = 31;

/** The days of a week, a month or longer on the rail; a click opens the day. */
export function DaysRail({
  today,
  onOpenDay,
}: {
  today: DayKey | null;
  onOpenDay: (day: DayKey) => void;
}) {
  const { value, error } = useCard(daysQuery);
  if (value === null) return <ListLoading error={error} rows={7} />;
  // Days to come hold nothing yet.
  const days = value.filter((d) => today === null || d.day <= today);
  const max = Math.max(1, ...days.map((d) => d.used_ms));
  const list = (some: DayTotals[]) => (
    <ul className="days-rail">
      {some.map((d) => (
        <DayRow key={d.day} day={d} max={max} onOpen={onOpenDay} />
      ))}
    </ul>
  );
  const more = days.length - SHOWN;
  return (
    <>
      {more > 0 && (
        <MoreList label={`+ ${String(more)} earlier days`} title="Days">
          {list(days)}
        </MoreList>
      )}
      {list(days.slice(-SHOWN))}
    </>
  );
}
