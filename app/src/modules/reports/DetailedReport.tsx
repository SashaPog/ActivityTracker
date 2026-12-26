import type {
  Report,
  ReportCategories,
  ReportDetail,
  ReportSession,
} from "../../api";
import { CountBars } from "../../dashboard/CountBars";
import { Grid } from "../../dashboard/HeatmapCard";
import { localTime } from "../../dashboard/strip";
import { formatDuration } from "../../format";
import { Rows } from "./Rows";
import { weekday } from "./ShortReport";
import "../../dashboard/habits.css";

const BLOCKS: Record<string, string> = {
  browser: "Browser · top 10",
  apps: "Apps · top 10",
  games: "Games · played, top 10",
};

function Sessions({ sessions }: { sessions: ReportSession[] }) {
  return (
    <section className="card settings-card report-wide" aria-label="Sessions">
      <h2>Game sessions</h2>
      {sessions.length === 0 && <p className="label">No games this week.</p>}
      <ul className="report-list">
        {sessions.map((s) => (
          <li key={`${s.name} ${String(s.start_ms)}`}>
            <span className="report-day">
              {weekday(new Date(s.start_ms).toLocaleDateString("sv"))}{" "}
              {localTime(s.start_ms)}–{localTime(s.end_ms)}
            </span>
            <span className="report-name">{s.name}</span>
            <span>
              open {formatDuration(s.end_ms - s.start_ms)} · played{" "}
              {formatDuration(s.time.active_ms)} · passive{" "}
              {formatDuration(s.time.passive_ms)} · AFK{" "}
              {formatDuration(s.time.afk_ms)}
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}

/** Each day's used time, split by productivity level. */
function LevelDays(props: { report: Report; categories: ReportCategories }) {
  const { levels, level_days } = props.categories;
  const sum = (day: number[]) => day.reduce((a, b) => a + b, 0);
  const most = Math.max(1, ...level_days.map(sum));
  return (
    <section className="card settings-card report-half" aria-label="Levels">
      <h2>Productivity per day</h2>
      <ul className="report-list">
        {level_days.map((day, d) => (
          <li key={props.report.days[d]?.day}>
            <span className="report-day">
              {weekday(props.report.days[d]?.day ?? "")}
            </span>
            <span className="report-track">
              {day.map((ms, i) => (
                <i
                  key={levels[i]?.name}
                  title={`${levels[i]?.name ?? ""}: ${formatDuration(ms)}`}
                  style={{
                    width: `${String((ms * 100) / most)}%`,
                    background: `var(--level-${String(i)})`,
                  }}
                />
              ))}
            </span>
            <span>{formatDuration(sum(day))}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}

function Habits({ report, detail }: { report: Report; detail: ReportDetail }) {
  const switches = detail.switches.map((count, d) => ({
    label: weekday(report.days[d]?.day ?? ""),
    count,
  }));
  return (
    <>
      <section className="card habit report-half" aria-label="Hours">
        <h2>Hours of the week</h2>
        <Grid days={detail.heat} />
      </section>
      <section className="card habit report-half" aria-label="Switches">
        <h2>Switches between apps per day</h2>
        <CountBars counts={switches} name="Switches per day" />
      </section>
    </>
  );
}

/** Everything of the week, below the short version. */
export function DetailedReport({ report }: { report: Report }) {
  const { detail, categories } = report;
  if (!detail) return null;
  return (
    <div className="report-grid">
      {detail.blocks.map((b) => (
        <Rows key={b.block} title={BLOCKS[b.block] ?? ""} rows={b.entries} />
      ))}
      <Sessions sessions={detail.sessions} />
      {categories && (
        <>
          <Rows title="All categories" rows={categories.categories} />
          <LevelDays report={report} categories={categories} />
        </>
      )}
      <Habits report={report} detail={detail} />
    </div>
  );
}
