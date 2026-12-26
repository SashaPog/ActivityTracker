import type { ReactNode } from "react";
import { DayPick } from "./DayPick";
import { headerText, type HeaderRange } from "./header";
import { RangePicker, type RangeActions } from "./RangePicker";

/** Dashboard detail level (SPEC §9.2). */
export type DetailLevel = "compact" | "intermediate" | "detailed";

/** Detailed is its lite version (task 4.9) until 7.5. */
const LEVELS: { level: DetailLevel; label: string; ready: boolean }[] = [
  { level: "compact", label: "Compact", ready: true },
  { level: "intermediate", label: "Intermediate", ready: true },
  { level: "detailed", label: "Detailed", ready: true },
];

export interface TopBarProps extends RangeActions {
  range: HeaderRange;
  level: DetailLevel;
  onLevel: (l: DetailLevel) => void;
  /** What stands in the header in a wide window: the Now bar. */
  now?: ReactNode;
}

export function TopBar(p: TopBarProps) {
  const { title, sub } = headerText(p.range);
  return (
    <header className="topbar">
      <div className="topbar-title">
        <h1>
          <DayPick range={p.range} onDay={p.onDay} label={title} />
        </h1>
        {sub && <div className="topbar-sub">{sub}</div>}
      </div>
      {p.now}
      <div className="topbar-controls">
        <RangePicker
          range={p.range}
          onKind={p.onKind}
          onStep={p.onStep}
          onToday={p.onToday}
          onDay={p.onDay}
        />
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
