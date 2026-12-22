import { useRef, useState } from "react";
import type { DayStrip as DayStripData } from "../api";
import { stripsQuery } from "./cardQueries";
import { CardError, useCard, useDashboardView } from "./DashboardView";
import { DayStrip } from "./DayStrip";
import {
  dayLabel,
  fitDay,
  fitSpan,
  hourTicks,
  PENDING_STATE,
  STRIP_STATES,
  tickStepHours,
} from "./strip";

/** Where the "Whole day / Active hours" choice is kept until P.3 moves it
 * into the settings store. */
const FIT_KEY = "ui.strip_fit";

function loadFit(): boolean {
  try {
    return localStorage.getItem(FIT_KEY) === "active";
  } catch {
    return false;
  }
}

function saveFit(on: boolean) {
  try {
    localStorage.setItem(FIT_KEY, on ? "active" : "day");
  } catch {
    // Not stored: the choice lasts until the window closes.
  }
}

/** `first` and `last` label stay inside the strip; the others are centred. */
function tickClass(i: number, count: number): string {
  if (i === 0) return "first";
  return i === count - 1 ? "last" : "";
}

/**
 * The day timeline card (SPEC §9.2): one strip for a day, seven mini
 * strips for a week, with a state legend and hour labels. "Active hours"
 * (task 4.8) fits the strips to the tracked span (one span for the week).
 */
function TimelineView({ days }: { days: DayStripData[] }) {
  const legend = useRef<HTMLDivElement>(null);
  const [fit, setFit] = useState(loadFit);
  if (days.length === 0) return null;
  const week = days.length > 1;
  const span = fit ? fitSpan(days) : null;
  const shown = days.map((d) => fitDay(d, span));
  const first = shown[0];
  const ticks = hourTicks(first.range, tickStepHours(first.range));
  const pending = days.some((d) => d.bars.some((b) => b.state === "pending"));
  const legendStates = pending
    ? [...STRIP_STATES, PENDING_STATE]
    : STRIP_STATES;
  const choose = (on: boolean) => {
    setFit(on);
    saveFit(on);
  };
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
        <div className="segmented" role="group" aria-label="Strip span">
          <button
            type="button"
            aria-pressed={!fit}
            onClick={() => {
              choose(false);
            }}
          >
            Whole day
          </button>
          <button
            type="button"
            aria-pressed={fit}
            title="From the first to the last tracked minute, rounded out to the hour"
            onClick={() => {
              choose(true);
            }}
          >
            Active hours
          </button>
        </div>
      </div>
      <div className={week ? "timeline-rows week" : "timeline-rows"}>
        {shown.map((d) => {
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
                className={tickClass(i, ticks.length)}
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

/** The timeline card with its own query: nothing for a month (no strips). */
export function TimelineCard() {
  const { kind } = useDashboardView();
  const { value, error } = useCard(stripsQuery, { enabled: kind !== "month" });
  if (value === null) return <CardError error={error} />;
  return <TimelineView days={value} />;
}
