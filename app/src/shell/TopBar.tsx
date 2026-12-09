import type { DayKey } from "../api";
import { dayStartHint } from "../format";
import { isAtOrAfter, rangeLabel, type RangeKind } from "../range";

/** Dashboard detail level (SPEC §9.2). */
export type DetailLevel = "compact" | "intermediate" | "detailed";

const KINDS: { kind: RangeKind; label: string }[] = [
  { kind: "day", label: "Day" },
  { kind: "week", label: "Week" },
  { kind: "month", label: "Month" },
];

/** Only Compact exists until phase 7. */
const LEVELS: { level: DetailLevel; label: string; ready: boolean }[] = [
  { level: "compact", label: "Compact", ready: true },
  { level: "intermediate", label: "Intermediate", ready: false },
  { level: "detailed", label: "Detailed", ready: false },
];

export interface TopBarProps {
  kind: RangeKind;
  day: DayKey;
  /** `null` until the current day is known. */
  today: DayKey | null;
  level: DetailLevel;
  /** `day_start_hour`, `null` until known. */
  dayStartHour: number | null;
  onKind: (k: RangeKind) => void;
  /** Moves by one range: -1 for ◀, +1 for ▶. */
  onStep: (delta: -1 | 1) => void;
  onToday: () => void;
  onLevel: (l: DetailLevel) => void;
}

export function TopBar(p: TopBarProps) {
  const atToday = p.today !== null && isAtOrAfter(p.day, p.kind, p.today);
  const hint = p.dayStartHour === null ? null : dayStartHint(p.dayStartHour);
  return (
    <header className="topbar">
      <div className="segmented" role="group" aria-label="Range">
        {KINDS.map(({ kind, label }) => (
          <button
            key={kind}
            type="button"
            aria-pressed={kind === p.kind}
            onClick={() => {
              p.onKind(kind);
            }}
          >
            {label}
          </button>
        ))}
      </div>
      <div className="range-nav">
        <button
          type="button"
          aria-label="Previous"
          onClick={() => {
            p.onStep(-1);
          }}
        >
          ◀
        </button>
        <span className="range-label">
          {rangeLabel(p.day, p.kind)}
          {hint && <small className="day-start">{hint}</small>}
        </span>
        <button
          type="button"
          aria-label="Next"
          disabled={atToday}
          onClick={() => {
            p.onStep(1);
          }}
        >
          ▶
        </button>
        <button type="button" disabled={atToday} onClick={p.onToday}>
          Today
        </button>
      </div>
      <div className="segmented" role="group" aria-label="Detail level">
        {LEVELS.map(({ level, label, ready }) => (
          <button
            key={level}
            type="button"
            aria-pressed={level === p.level}
            disabled={!ready}
            title={ready ? undefined : "Coming in a later phase"}
            onClick={() => {
              p.onLevel(level);
            }}
          >
            {label}
          </button>
        ))}
      </div>
    </header>
  );
}
