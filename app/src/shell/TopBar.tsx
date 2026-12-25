import type { ReactNode } from "react";
import { isAtOrAfter, type RangeKind } from "../range";
import { headerText, type HeaderRange } from "./header";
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
  range: HeaderRange;
  level: DetailLevel;
  onKind: (k: RangeKind) => void;
  /** Moves by one range: -1 for ◀, +1 for ▶. */
  onStep: (delta: -1 | 1) => void;
  onToday: () => void;
  onLevel: (l: DetailLevel) => void;
  /** What stands in the header in a wide window: the Now bar. */
  now?: ReactNode;
}

export function TopBar(p: TopBarProps) {
  const { kind, day, today } = p.range;
  const atToday = today !== null && isAtOrAfter(day, kind, today);
  const { title, sub } = headerText(p.range);
  return (
    <header className="topbar">
      <div className="topbar-title">
        <h1>{title}</h1>
        {sub && <div className="topbar-sub">{sub}</div>}
      </div>
      {p.now}
      <div className="topbar-controls">
        <div className="segmented" role="group" aria-label="Range">
          {KINDS.map(({ kind: k, label }) => (
            <button
              key={k}
              type="button"
              aria-pressed={k === kind}
              onClick={() => {
                p.onKind(k);
              }}
            >
              {label}
            </button>
          ))}
        </div>
        <button
          type="button"
          className="control icon"
          aria-label={`Previous ${kind}`}
          onClick={() => {
            p.onStep(-1);
          }}
        >
          {icons.prev}
        </button>
        <button
          type="button"
          className="control icon"
          aria-label={`Next ${kind}`}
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
