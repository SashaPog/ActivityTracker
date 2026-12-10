import type { ReactNode } from "react";
import type { BlockTotals, DayKey, Summary } from "../api";
import { formatDuration, percentShares } from "../format";
import type { RangeKind } from "../range";
import { icons } from "../shell/icons";
import { TimelineCard } from "./TimelineCard";
import { useDashboardStats } from "./useDashboardStats";

/**
 * The Compact dashboard (SPEC §9.2): a summary card, one card per block and
 * the day timeline (day and week ranges).
 */
export function Dashboard({
  kind,
  day,
  isCurrent,
}: {
  kind: RangeKind;
  day: DayKey | null;
  /** Whether the range contains today ("Used today"). */
  isCurrent: boolean;
}) {
  const { stats, error } = useDashboardStats(kind, day);
  return (
    <>
      {error && <p className="error">{error}</p>}
      {stats && (
        <>
          <SummaryCard
            summary={stats.summary}
            label={isCurrent && kind === "day" ? "Used today" : "Used"}
          />
          <section className="blocks" aria-label="Blocks">
            <BlockCard
              title="Browser"
              icon={icons.browser}
              totals={stats.blocks.browser}
            />
            <BlockCard
              title="Games"
              icon={icons.games}
              totals={stats.blocks.games}
              games
            />
            <BlockCard
              title="Apps"
              icon={icons.apps}
              totals={stats.blocks.apps}
            />
          </section>
          <TimelineCard days={stats.strips} />
        </>
      )}
    </>
  );
}

const STATES = [
  { key: "active_ms", label: "Active", className: "active" },
  { key: "passive_ms", label: "Passive", className: "passive" },
  { key: "afk_ms", label: "AFK", className: "afk" },
] as const;

/** A stacked bar of `parts` (ms) in state colors; empty parts take no room. */
function StateBar({
  parts,
  thin = false,
}: {
  parts: readonly { className: string; ms: number; label: string }[];
  thin?: boolean;
}) {
  const shares = percentShares(parts.map((p) => p.ms));
  return (
    <div
      className={thin ? "state-bar thin" : "state-bar"}
      role="img"
      aria-label={parts
        .map((p, i) => `${p.label} ${String(shares[i] ?? 0)}%`)
        .join(", ")}
    >
      {parts
        .filter((p) => p.ms > 0)
        .map((p) => (
          <span
            key={p.className}
            className={`seg ${p.className}`}
            style={{ flexGrow: p.ms }}
          />
        ))}
    </div>
  );
}

/** Used time, the active / passive / AFK bar and legend; away and desktop apart. */
function SummaryCard({ summary, label }: { summary: Summary; label: string }) {
  const parts = STATES.map((s) => ({
    className: s.className,
    label: s.label,
    ms: summary[s.key],
  }));
  const shares = percentShares(parts.map((p) => p.ms));
  return (
    <section className="card summary" aria-label="Summary">
      <div className="summary-total">
        <div className="label">{label}</div>
        <div className="big">{formatDuration(summary.used_ms)}</div>
        <div className="label">
          Away {formatDuration(summary.away_ms)}, not counted
        </div>
        <div
          className="label"
          title="No app in front: desktop, taskbar or a minimized window."
        >
          Desktop {formatDuration(summary.desktop_ms)}, not counted
        </div>
      </div>
      <div className="summary-states">
        <StateBar parts={parts} />
        <ul className="legend">
          {parts.map((p, i) => (
            <li key={p.className}>
              <span className="legend-name">
                <span className={`swatch ${p.className}`} />
                {p.label}
              </span>
              <span className="legend-value">
                {formatDuration(p.ms)}{" "}
                <span className="pct">{shares[i] ?? 0}%</span>
              </span>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}

function BlockCard({
  title,
  icon,
  totals,
  games = false,
}: {
  title: string;
  icon: ReactNode;
  totals: BlockTotals;
  games?: boolean;
}) {
  const passive = totals.used_ms - totals.active_ms;
  const afk = totals.open_ms - totals.used_ms;
  return (
    <article className="card block">
      <h2>
        {icon}
        {title}
      </h2>
      <div className="big">{formatDuration(totals.used_ms)}</div>
      {games && totals.open_ms > 0 && (
        <StateBar
          thin
          parts={[
            { className: "active", label: "Played", ms: totals.active_ms },
            { className: "passive", label: "Passive", ms: passive },
            { className: "afk", label: "AFK", ms: afk },
          ]}
        />
      )}
      <div className="label">
        {games
          ? `open ${formatDuration(totals.open_ms)} · played ${formatDuration(totals.active_ms)}`
          : "used"}
      </div>
    </article>
  );
}
