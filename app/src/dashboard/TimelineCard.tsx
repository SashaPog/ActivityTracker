import { use, useRef, useState } from "react";
import type { Arrangement } from "./useDashboardSettings";
import { ownDays, type RangeKind } from "../range";
import { NavigateContext } from "../shell/NavigateContext";
import type { DayStrip as DayStripData } from "../api";
import { stripsQuery } from "./cardQueries";
import { useArrangement, useCard, useDashboardView } from "./DashboardView";
import { BoneBox, LoadingCard } from "../shell/Loading";
import { Empty } from "../shell/Empty";
import { noneWhen } from "./when";
import { DayStrip } from "./DayStrip";
import type { Span } from "../strip/span";
import { ZoomableStrip, zoomedTicks } from "./ZoomableStrip";
import { MANIFESTS } from "../modules";
import { Panel } from "../strip/Panel";
import "../strip/marks.css";
import { useDayPieces } from "./useDayPieces";
import {
  dayLabel,
  fitDay,
  fitSpan,
  hourTicks,
  PENDING_STATE,
  STRIP_STATES,
  tickStepHours,
  type HourTick,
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
function tickClass(x: number): string {
  if (x <= 0.02) return "first";
  return x >= 0.98 ? "last" : "";
}

function Ticks({ ticks, week }: { ticks: HourTick[]; week: boolean }) {
  return (
    <div className="timeline-row">
      {week && <span className="timeline-day" />}
      <div className="timeline-ticks" aria-hidden="true">
        {ticks.map((t) => (
          <span
            key={t.label + String(t.x)}
            className={tickClass(t.x)}
            style={{ left: `${String(t.x * 100)}%` }}
          >
            {t.label}
          </span>
        ))}
      </div>
    </div>
  );
}

function Legend({ days }: { days: DayStripData[] }) {
  const pending = days.some((d) => d.bars.some((b) => b.state === "pending"));
  const states = pending ? [...STRIP_STATES, PENDING_STATE] : STRIP_STATES;
  return (
    <ul className="timeline-legend">
      {states.map((s) => (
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
  );
}

const SPANS: [boolean, string][] = [
  [false, "Whole day"],
  [true, "Active hours"],
];

/** "Whole day" or "Active hours"; neither is pressed while zoomed. */
function SpanChoice(props: {
  fit: boolean;
  zoomed: boolean;
  onChoose: (fit: boolean) => void;
}) {
  return (
    <div className="segmented" role="group" aria-label="Strip span">
      {SPANS.map(([fit, label]) => (
        <button
          key={label}
          type="button"
          aria-pressed={!props.zoomed && props.fit === fit}
          title={
            fit
              ? "From the first to the last tracked minute, rounded out to the hour"
              : undefined
          }
          onClick={() => {
            props.onChoose(fit);
          }}
        >
          {label}
        </button>
      ))}
    </div>
  );
}

/** To the Timeline screen, minute by minute. */
function OpenTimeline() {
  const go = use(NavigateContext);
  return (
    <button
      type="button"
      className="card-link"
      onClick={() => {
        go("timeline");
      }}
    >
      Open timeline
    </button>
  );
}

/** A strip per day is readable for a week; longer ranges have none. */
const hasStrips = (kind: RangeKind) =>
  kind !== "month" && (ownDays(kind) ?? 1) <= 7;

function titleOf(kind: RangeKind): string {
  if (kind === "day") return "Day timeline";
  return kind === "week" ? "Week timeline" : "Timeline by day";
}

/** The span chosen and, for one day, what it was zoomed to. */
function useSpans(span: Arrangement["span"], days: DayStripData[]) {
  const [fit, setFit] = useState(() =>
    span === "last" ? loadFit() : span === "active",
  );
  const [zoom, setZoom] = useState<{ day: string; span: Span } | null>(null);
  const zoomed = days.length === 1 && zoom?.day === days[0].day ? zoom : null;
  const fitted = fit ? fitSpan(days) : null;
  const shown = days.map((d) =>
    zoomed
      ? { ...d, range: { from_ms: zoomed.span.lo, to_ms: zoomed.span.hi } }
      : fitDay(d, fitted),
  );
  const choose = (on: boolean) => {
    setZoom(null);
    setFit(on);
    saveFit(on);
  };
  const onSpan = (span: Span) => {
    setZoom({ day: days[0].day, span });
  };
  return { fit, zoomed, shown, choose, onSpan };
}

/**
 * The day timeline card (SPEC §9.2): one strip for a day, which zooms and
 * pans, or seven mini strips for a week, with a state legend and hour
 * labels. "Active hours" (task 4.8) fits the strips to the tracked span
 * (one span for the week).
 */
function TimelineView({ days }: { days: DayStripData[] }) {
  const { kind } = useDashboardView();
  const legend = useRef<HTMLDivElement>(null);
  const own = useArrangement();
  const { fit, zoomed, shown, choose, onSpan } = useSpans(own.span, days);
  const day = useDayPieces(days.length === 1 ? days[0].day : null);
  if (days.length === 0) return null;
  const week = days.length > 1;
  const title = titleOf(kind);
  const whole = { lo: days[0].range.from_ms, hi: days[0].range.to_ms };
  const range = shown[0].range;
  const ticks = zoomed
    ? zoomedTicks(zoomed.span, whole)
    : hourTicks(range, tickStepHours(range));
  return (
    <section
      className="card timeline"
      aria-label={title}
      data-tall={own.tall || undefined}
    >
      <div className="timeline-head" ref={legend}>
        <h2>{title}</h2>
        <div className="timeline-tools">
          <SpanChoice fit={fit} zoomed={zoomed !== null} onChoose={choose} />
          <OpenTimeline />
        </div>
      </div>
      <div className={`strip-frame timeline-rows${week ? " week" : ""}`}>
        {shown.map((d) => {
          const label = dayLabel(d.day);
          return (
            <div className="timeline-row" key={d.day}>
              {week && <span className="timeline-day">{label}</span>}
              {week ? (
                <DayStrip strip={d} label={label} mini avoid={legend} />
              ) : (
                <ZoomableStrip
                  strip={d}
                  day={whole}
                  label={label}
                  avoid={legend}
                  onSpan={onSpan}
                  pieces={day.pieces}
                  onPick={day.choose}
                />
              )}
            </div>
          );
        })}
        <Ticks ticks={ticks} week={week} />
      </div>
      <Legend days={days} />
      {day.chosen && (
        <Panel
          piece={day.chosen}
          categories={day.categories}
          all={MANIFESTS}
          onClose={day.close}
          onDone={day.done}
        />
      )}
    </section>
  );
}

/** The timeline card with its own query: nothing for a month (no strips). */
export function TimelineCard() {
  const { kind, isCurrent } = useDashboardView();
  const { value, error } = useCard(stripsQuery, { enabled: hasStrips(kind) });
  if (!hasStrips(kind)) return null;
  const title = titleOf(kind);
  if (value === null)
    return (
      <LoadingCard title={title} className="timeline" error={error}>
        <BoneBox height={kind === "day" ? 112 : 184} />
      </LoadingCard>
    );
  if (value.every((d) => d.bars.length === 0))
    return (
      <section className="card timeline" aria-label={title}>
        <h2>{title}</h2>
        <div className="strip-frame">
          <Empty
            title={`Nothing recorded ${noneWhen(kind, isCurrent)}.`}
            hint={
              isCurrent
                ? "Each minute you use the PC becomes a piece of this strip."
                : undefined
            }
          />
        </div>
      </section>
    );
  return <TimelineView days={value} />;
}
