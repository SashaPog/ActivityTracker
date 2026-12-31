import { statsFocus, type Focus, type Run } from "../api";
import { formatDuration } from "../format";
import { icons } from "../shell/icons";
import { MoreList } from "../shell/MoreList";
import { DETAIL_PAGE } from "./detail";
import { ColumnBars } from "./ColumnBars";
import { barLabel, rangeCounts } from "./counts";
import { Facts } from "./Facts";
import { useDashboardView } from "./DashboardView";
import { BoneBox, LoadingCard } from "../shell/Loading";
import { Empty } from "../shell/Empty";
import { noneWhen } from "./when";
import { localTime } from "../clock";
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
              `${barLabel(new Date(r.start_ms).toLocaleDateString("sv"))} · `}
            {localTime(r.start_ms)}–{localTime(r.end_ms)}
          </span>
          <span>{formatDuration(r.end_ms - r.start_ms)}</span>
        </li>
      ))}
    </ul>
  );
}

function Summary({ focus, days }: { focus: Focus; days: Focus["days"] }) {
  const longest = [...focus.sessions]
    .sort((a, b) => b.end_ms - b.start_ms - (a.end_ms - a.start_ms))
    .slice(0, LONGEST);
  return (
    <>
      <Facts
        list={[
          ["Sessions", focus.sessions.length],
          ["Average", formatDuration(focus.average_ms)],
          ["Longest", formatDuration(focus.longest_ms)],
        ]}
      />
      <ColumnBars counts={days} name="Sessions per day" />
      <h3 className="habit-sub">Longest three</h3>
      <Sessions runs={longest} dated />
    </>
  );
}

function Body({ focus }: { focus: Focus }) {
  const { kind, day, isCurrent } = useDashboardView();
  if (focus.sessions.length === 0)
    return <Empty title={`No focus sessions ${noneWhen(kind, isCurrent)}.`} />;
  const all = focus.sessions;
  if (kind === "day")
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
  return <Summary focus={focus} days={rangeCounts(focus.days, kind, day)} />;
}

/** Long stretches on one thing (SPEC §8). */
export function FocusCard() {
  const { kind } = useDashboardView();
  const { value, error } = useRangeQuery(statsFocus);
  if (value === null)
    return (
      <LoadingCard
        title="Focus sessions"
        icon={icons.focus}
        className="habit pair"
        error={error}
      >
        <BoneBox height={160} />
      </LoadingCard>
    );
  return (
    <section className="card habit pair" aria-label="Focus sessions">
      <div className="habit-head">
        <h2>
          {icons.focus}
          Focus sessions
        </h2>
        <span className="label">
          {kind === "day"
            ? `${String(value.sessions.length)} on this day`
            : "per day"}
        </span>
      </div>
      <p className="label">
        Time you stayed with one category for 25 minutes or more without a
        break. Going AFK ends it.
      </p>
      <Body focus={value} />
    </section>
  );
}
