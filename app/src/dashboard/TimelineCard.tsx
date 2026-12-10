import { useRef } from "react";
import type { DayStrip as DayStripData } from "../api";
import { DayStrip } from "./DayStrip";
import { dayLabel, hourTicks, PENDING_STATE, STRIP_STATES } from "./strip";

/**
 * The day timeline card (SPEC §9.2): one strip for a day, seven mini
 * strips for a week, with a state legend and hour labels.
 */
export function TimelineCard({ days }: { days: DayStripData[] }) {
  const legend = useRef<HTMLDivElement>(null);
  if (days.length === 0) return null;
  const first = days[0];
  const week = days.length > 1;
  const ticks = hourTicks(first.range);
  const pending = days.some((d) => d.bars.some((b) => b.state === "pending"));
  const legendStates = pending
    ? [...STRIP_STATES, PENDING_STATE]
    : STRIP_STATES;
  return (
    <section className="card timeline" aria-label="Day timeline">
      <div className="timeline-head" ref={legend}>
        <h2>{week ? "Week timeline" : "Day timeline"}</h2>
        <ul className="timeline-legend">
          {legendStates.map((s) => (
            <li key={s.state}>
              <span className={`swatch ${s.state}`} />
              {s.label}
            </li>
          ))}
          <li title="The tracker was not running.">
            <span className="swatch no-data" />
            No data
          </li>
        </ul>
      </div>
      <div className={week ? "timeline-rows week" : "timeline-rows"}>
        {days.map((d) => {
          const label = dayLabel(d.day);
          return (
            <div className="timeline-row" key={d.day}>
              {week && <span className="timeline-day">{label}</span>}
              <DayStrip strip={d} label={label} mini={week} avoid={legend} />
            </div>
          );
        })}
        <div className="timeline-row">
          {week && <span className="timeline-day" />}
          <div className="timeline-ticks" aria-hidden="true">
            {ticks.map((t, i) => (
              <span
                key={i}
                className={
                  i === 0 ? "first" : i === ticks.length - 1 ? "last" : ""
                }
                style={{ left: `${String(t.x * 100)}%` }}
              >
                {t.label}
              </span>
            ))}
          </div>
        </div>
      </div>
    </section>
  );
}
