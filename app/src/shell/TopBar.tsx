import type { DayKey } from "../api";
import { isAtOrAfter, type RangeKind } from "../range";
import { headerText } from "./header";
import { icons } from "./icons";

/** Dashboard detail level (SPEC §9.2). */
export type DetailLevel = "compact" | "intermediate" | "detailed";

const KINDS: { kind: RangeKind; label: string }[] = [
  { kind: "day", label: "Day" },
  { kind: "week", label: "Week" },
  { kind: "month", label: "Month" },
];

/** Detailed is its lite version (task 4.9); Intermediate comes in 7.4. */
const LEVELS: { level: DetailLevel; label: string; ready: boolean }[] = [
  { level: "compact", label: "Compact", ready: true },
  { level: "intermediate", label: "Intermediate", ready: false },
  { level: "detailed", label: "Detailed", ready: true },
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
  const { title, sub } = headerText(p.day, p.kind, p.today, p.dayStartHour);
  return (
    <header className="topbar">
      <div className="topbar-title">
        <h1>{title}</h1>
        {sub && <div className="topbar-sub">{sub}</div>}
      </div>
      <div className="topbar-controls">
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
        <button
          type="button"
          className="control icon"
          aria-label={`Previous ${p.kind}`}
          onClick={() => {
            p.onStep(-1);
          }}
        >
          {icons.prev}
        </button>
        <button
          type="button"
          className="control icon"
          aria-label={`Next ${p.kind}`}
          disabled={atToday}
          onClick={() => {
            p.onStep(1);
          }}
        >
          {icons.next}
        </button>
        <button
          type="button"
          className="control"
          disabled={atToday}
          onClick={p.onToday}
        >
          Today
        </button>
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
      </div>
    </header>
  );
}
