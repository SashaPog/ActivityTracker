import type { Report, ReportCategories, ReportDetail } from "../../api";
import { Grid } from "../../dashboard/HeatmapCard";
import { formatDuration } from "../../format";
import { icons } from "../../shell/icons";
import { Columns } from "./Columns";
import { Rows } from "./Rows";
import { Sessions } from "./Sessions";
import { weekday } from "./ShortReport";
import { TopBlock } from "./TopBlock";
import "../../dashboard/habits.css";

const sum = (day: number[]) => day.reduce((a, b) => a + b, 0);

/** Each day's used time, split by productivity level. */
function LevelDays(props: { report: Report; categories: ReportCategories }) {
  const { levels, level_days } = props.categories;
  const most = Math.max(1, ...level_days.map(sum));
  const columns = level_days.map((day, d) => ({
    label: weekday(props.report.days[d]?.day ?? ""),
    value: formatDuration(sum(day)),
    height: (sum(day) * 100) / most,
    parts: day.map((ms, i) => (
      <i
        key={levels[i]?.name}
        title={`${levels[i]?.name ?? ""}: ${formatDuration(ms)}`}
        style={{ flexGrow: ms, background: `var(--level-${String(i)})` }}
      />
    )),
  }));
  return (
    <section className="report-half" aria-label="Levels">
      <h2>Productivity per day</h2>
      <Columns name="Productivity per day" columns={columns} />
      <ul className="report-legend">
        {levels.map((level, i) => (
          <li key={level.name}>
            <i
              className="report-swatch"
              style={{ background: `var(--level-${String(i)})` }}
            />
            {level.name}
          </li>
        ))}
      </ul>
    </section>
  );
}

function Habits({ report, detail }: { report: Report; detail: ReportDetail }) {
  const most = Math.max(1, ...detail.switches);
  const columns = detail.switches.map((count, d) => ({
    label: weekday(report.days[d]?.day ?? ""),
    value: String(count),
    height: (count * 100) / most,
  }));
  return (
    <>
      <section className="habit report-half" aria-label="Hours">
        <h2>
          {icons.calendar}
          Hours of the week
        </h2>
        <Grid days={detail.heat} start={new Date(report.start_ms).getHours()} />
      </section>
      <section className="report-half" aria-label="Switches">
        <h2>{icons.switches}Switches between apps per day</h2>
        <Columns name="Switches per day" columns={columns} />
      </section>
    </>
  );
}

/** Everything of the week, below the short version. */
export function DetailedReport({ report }: { report: Report }) {
  const { detail, categories } = report;
  if (!detail) return null;
  const games = detail.blocks.find((b) => b.block === "games")?.entries ?? [];
  return (
    <div className="report-grid">
      {detail.blocks.map((b) => (
        <TopBlock key={b.block} block={b} />
      ))}
      <Sessions sessions={detail.sessions} games={games} />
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
