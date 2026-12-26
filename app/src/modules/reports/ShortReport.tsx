import type { Report } from "../../api";
import { localTime } from "../../dashboard/strip";
import { formatDuration, STATE_LABELS } from "../../format";
import { rangeLabel } from "../../range";
import { Change } from "./Change";
import { Rows } from "./Rows";

/** "Mon" of a day. */
export function weekday(day: string): string {
  return new Date(`${day}T12:00`).toLocaleDateString("en", {
    weekday: "short",
  });
}

function Totals({ report }: { report: Report }) {
  const { totals, before } = report;
  const states = ["active", "passive", "afk"] as const;
  return (
    <section className="card settings-card report-half" aria-label="Used">
      <h2>Used this week</h2>
      <p className="report-big">{formatDuration(totals.used_ms)}</p>
      <p className="label">
        <Change ms={totals.used_ms} before={before.used_ms} /> vs the week
        before
      </p>
      <ul className="report-list">
        {states.map((s) => (
          <li key={s}>
            <i className={`report-swatch ${s}`} />
            <span className="report-name">{STATE_LABELS[s]}</span>
            <span>{formatDuration(totals[`${s}_ms`])}</span>
            <Change
              ms={totals[`${s}_ms`]}
              before={before[`${s}_ms`]}
              lessIsBetter={s === "afk"}
            />
          </li>
        ))}
      </ul>
    </section>
  );
}

function Days({ report }: { report: Report }) {
  const most = Math.max(1, ...report.days.map((d) => d.used_ms));
  const best = report.days.find((d) => d.used_ms === most);
  return (
    <section className="card settings-card report-half" aria-label="Days">
      <h2>By day</h2>
      <ul className="report-list">
        {report.days.map((d) => (
          <li key={d.day}>
            <span className="report-day">{weekday(d.day)}</span>
            <span className="report-track">
              <i
                data-best={d.day === best?.day || undefined}
                style={{ width: `${String((d.used_ms * 100) / most)}%` }}
              />
            </span>
            <span>{formatDuration(d.used_ms)}</span>
          </li>
        ))}
      </ul>
      {best && (
        <p className="label">Most-used day: {rangeLabel(best.day, "day")}</p>
      )}
    </section>
  );
}

function Focus({ focus }: { focus: Report["focus"] }) {
  const day = focus && new Date(focus.start_ms).toLocaleDateString("sv");
  return (
    <section className="card settings-card report-half" aria-label="Focus">
      <h2>Longest focus session</h2>
      <p className="report-big">
        {focus ? formatDuration(focus.end_ms - focus.start_ms) : "None"}
      </p>
      {focus && day && (
        <p className="label">
          {focus.name} · {weekday(day)} {localTime(focus.start_ms)}–
          {localTime(focus.end_ms)}
        </p>
      )}
    </section>
  );
}

/** The week at a glance (SPEC §9.4). */
export function ShortReport({ report }: { report: Report }) {
  const { categories } = report;
  return (
    <div className="report-grid">
      <Totals report={report} />
      <Days report={report} />
      {categories && (
        <>
          <Rows
            title="Top categories"
            rows={categories.categories.slice(0, 3)}
          />
          <Rows
            title="Productivity"
            rows={categories.levels}
            color={(i) => `var(--level-${String(i)})`}
          />
        </>
      )}
      <Focus focus={report.focus} />
    </div>
  );
}
