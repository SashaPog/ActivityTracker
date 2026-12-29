import "./weekly.css";
import type { ReactNode } from "react";
import type { Report } from "../../api";
import { localTime } from "../../dashboard/strip";
import { formatDuration, STATE_LABELS } from "../../format";
import { rangeLabel } from "../../range";
import { icons } from "../../shell/icons";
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
    <div className="week-totals">
      <h2>Used this week</h2>
      <p className="week-big">{formatDuration(totals.used_ms)}</p>
      <p className="label">
        <Change ms={totals.used_ms} before={before.used_ms} /> vs the week
        before
      </p>
      <ul className="week-states">
        {states.map((s) => (
          <li key={s}>
            <span>
              <i className={`report-swatch ${s}`} />
              {STATE_LABELS[s]}
            </span>
            {formatDuration(totals[`${s}_ms`])}
            <Change
              ms={totals[`${s}_ms`]}
              before={before[`${s}_ms`]}
              lessIsBetter={s === "afk"}
            />
          </li>
        ))}
      </ul>
    </div>
  );
}

/** A day's time above its bar: whole hours, or minutes under one. */
const shortTime = (ms: number) =>
  ms < 3_600_000
    ? formatDuration(ms)
    : `${String(Math.floor(ms / 3_600_000))}\u00a0h`;

/** The day with the most used time, if any was used. */
function bestDay(report: Report) {
  const most = Math.max(1, ...report.days.map((d) => d.used_ms));
  return report.days.find((d) => d.used_ms === most);
}

function Days({ report }: { report: Report }) {
  const best = bestDay(report);
  return (
    <ul className="week-days" aria-label="By day">
      {report.days.map((d) => (
        <li
          key={d.day}
          data-best={d.day === best?.day || undefined}
          title={formatDuration(d.used_ms)}
        >
          <span>{shortTime(d.used_ms)}</span>
          <span className="week-bar">
            <i
              style={{
                height: `${String((d.used_ms * 100) / (best?.used_ms ?? 1))}%`,
              }}
            />
          </span>
          <span>{weekday(d.day)}</span>
        </li>
      ))}
    </ul>
  );
}

/** One fact with its icon: what, the value, and where it comes from. */
function Tile(props: {
  title: string;
  icon: ReactNode;
  value: string;
  note?: string;
}) {
  const { title, icon, value, note } = props;
  return (
    <section className="week-tile" aria-label={title}>
      <span className="week-icon">{icon}</span>
      <div>
        <div className="label">{title}</div>
        <b>{value}</b>
        {note && <div className="label">{note}</div>}
      </div>
    </section>
  );
}

function Focus({ focus }: { focus: Report["focus"] }) {
  const day = focus && new Date(focus.start_ms).toLocaleDateString("sv");
  return (
    <Tile
      title="Longest focus session"
      icon={icons.focus}
      value={focus ? formatDuration(focus.end_ms - focus.start_ms) : "None"}
      note={
        focus && day
          ? `${focus.name} · ${weekday(day)} ${localTime(focus.start_ms)}–${localTime(focus.end_ms)}`
          : undefined
      }
    />
  );
}

function MostUsed({ report }: { report: Report }) {
  const best = bestDay(report);
  return (
    <Tile
      title="Most-used day"
      icon={icons.flame}
      value={best ? rangeLabel(best.day, "day") : "None"}
      note={best && `${formatDuration(best.used_ms)} used`}
    />
  );
}

/** The week at a glance (SPEC §9.4). */
export function ShortReport({ report }: { report: Report }) {
  const { categories } = report;
  return (
    <div className="weekly">
      <section className="week-hero" aria-label="Used">
        <Totals report={report} />
        <Days report={report} />
      </section>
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
      <MostUsed report={report} />
    </div>
  );
}
