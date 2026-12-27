import { statsFocus, type Focus, type Run } from "../api";
import { formatDuration } from "../format";
import { icons } from "../shell/icons";
import { MoreList } from "../shell/MoreList";
import { DETAIL_PAGE } from "./detail";
import { rangeLabel } from "../range";
import { CountBars } from "./CountBars";
import { CardError, useDashboardView } from "./DashboardView";
import { localTime } from "./strip";
import { useRangeQuery } from "./useRangeQuery";
import "./habits.css";

/** How many of the longest a longer range lists. */
const LONGEST = 3;

function Sessions({ runs, dated }: { runs: Run[]; dated: boolean }) {
  return (
    <ul className="habit-list">
      {runs.map((r) => (
        <li key={r.start_ms}>
          <i
            className="habit-swatch"
            style={{ background: r.color ?? "var(--track-strong)" }}
          />
          <span className="habit-name">{r.name}</span>
          <span className="habit-when">
            {dated &&
              `${rangeLabel(new Date(r.start_ms).toLocaleDateString("sv"), "day")}, `}
            {localTime(r.start_ms)}–{localTime(r.end_ms)}
          </span>
          <span>{formatDuration(r.end_ms - r.start_ms)}</span>
        </li>
      ))}
    </ul>
  );
}

function Summary({ focus }: { focus: Focus }) {
  const longest = [...focus.sessions]
    .sort((a, b) => b.end_ms - b.start_ms - (a.end_ms - a.start_ms))
    .slice(0, LONGEST);
  return (
    <>
      <p>
        {focus.sessions.length} sessions · average{" "}
        {formatDuration(focus.average_ms)} · longest{" "}
        {formatDuration(focus.longest_ms)}
      </p>
      <CountBars counts={focus.days} name="Sessions per day" />
      <Sessions runs={longest} dated />
    </>
  );
}

function Body({ focus, day }: { focus: Focus; day: boolean }) {
  if (focus.sessions.length === 0)
    return <p className="label">None in this period.</p>;
  const all = focus.sessions;
  if (day)
    return (
      <>
        <Sessions runs={all.slice(0, DETAIL_PAGE)} dated={false} />
        {all.length > DETAIL_PAGE && (
          <MoreList
            label={`+ ${String(all.length - DETAIL_PAGE)} more sessions`}
            title="Focus sessions"
          >
            <Sessions runs={all} dated={false} />
          </MoreList>
        )}
      </>
    );
  return <Summary focus={focus} />;
}

/** Long stretches on one thing (SPEC §8). */
export function FocusCard() {
  const { kind } = useDashboardView();
  const { value, error } = useRangeQuery(statsFocus);
  if (value === null) return <CardError error={error} />;
  return (
    <section className="card habit pair" aria-label="Focus sessions">
      <div className="habit-head">
        <h2>
          {icons.focus}
          Focus sessions
        </h2>
        <span className="label">{value.sessions.length} in this period</span>
      </div>
      <p className="label">
        At least 25 minutes on one category or app, without a break over 30 s
        and without going AFK.
      </p>
      <Body focus={value} day={kind === "day"} />
    </section>
  );
}
