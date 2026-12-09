import type { BlockTotals, DayKey, Summary } from "../api";
import { formatDuration, percentShares } from "../format";
import type { RangeKind } from "../range";
import { useDashboardStats } from "./useDashboardStats";

/** The Compact dashboard (SPEC §9.2): one big number per block, plus cards. */
export function Dashboard({
  kind,
  day,
}: {
  kind: RangeKind;
  day: DayKey | null;
}) {
  const { stats, error } = useDashboardStats(kind, day);
  return (
    <div className="dashboard">
      {error && <p className="error">{error}</p>}
      {stats && (
        <>
          <section className="blocks" aria-label="Blocks">
            <BlockCard title="Browser" totals={stats.blocks.browser} />
            <BlockCard title="Games" totals={stats.blocks.games} games />
            <BlockCard title="Apps" totals={stats.blocks.apps} />
          </section>
          <section className="cards" aria-label="Summary">
            <StateCard summary={stats.summary} />
          </section>
        </>
      )}
    </div>
  );
}

function BlockCard({
  title,
  totals,
  games = false,
}: {
  title: string;
  totals: BlockTotals;
  games?: boolean;
}) {
  return (
    <article className="card block">
      <h2>{title}</h2>
      <p className="big">{formatDuration(totals.used_ms)}</p>
      <p className="sub">
        {games
          ? `open ${formatDuration(totals.open_ms)} · played ${formatDuration(totals.active_ms)}`
          : "used"}
      </p>
    </article>
  );
}

const STATES = [
  { key: "active_ms", label: "Active", className: "active" },
  { key: "passive_ms", label: "Passive", className: "passive" },
  { key: "afk_ms", label: "AFK", className: "afk" },
] as const;

/** Used time and the active / passive / AFK bar. */
function StateCard({ summary }: { summary: Summary }) {
  const shares = percentShares(STATES.map((s) => summary[s.key]));
  return (
    <article className="card states">
      <h2>
        Used <span className="big">{formatDuration(summary.used_ms)}</span>
      </h2>
      <div
        className="state-bar"
        role="img"
        aria-label={STATES.map(
          (s, i) => `${s.label} ${String(shares[i] ?? 0)}%`,
        ).join(", ")}
      >
        {STATES.map((s) => (
          <span
            key={s.key}
            className={`seg ${s.className}`}
            style={{ flexGrow: summary[s.key] }}
          />
        ))}
      </div>
      <ul className="legend">
        {STATES.map((s, i) => (
          <li key={s.key}>
            <span className={`swatch ${s.className}`} />
            {s.label} {formatDuration(summary[s.key])}{" "}
            <span className="pct">{shares[i] ?? 0}%</span>
          </li>
        ))}
        <li className="apart">Away {formatDuration(summary.away_ms)}</li>
        <li
          className="apart"
          title="No app in front: desktop, taskbar or a minimized window. Not used time."
        >
          Desktop {formatDuration(summary.desktop_ms)}
        </li>
      </ul>
    </article>
  );
}
