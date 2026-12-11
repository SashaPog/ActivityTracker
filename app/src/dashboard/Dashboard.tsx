import { useEffect, type ReactNode } from "react";
import {
  liveSetDetail,
  type Block,
  type DayKey,
  type Live,
  type Top,
} from "../api";
import { formatDuration } from "../format";
import type { RangeKind } from "../range";
import type { DetailLevel } from "../shell/TopBar";
import { icons } from "../shell/icons";
import type { ShownBlockTotals, ShownSummary } from "./live";
import { NowBar } from "./NowBar";
import { usedParts, type UsedPart } from "./summary";

/**
 * Live timers show seconds on Today (task 3.5.4). A setting in P.3 ("Show
 * seconds in live timers", default on) will drive this.
 */
const SHOW_LIVE_SECONDS = true as boolean;
import { TimelineCard } from "./TimelineCard";
import { topRows } from "./top";
import {
  TOP_SITES,
  useDashboardStats,
  type StatsQuery,
} from "./useDashboardStats";
import { DetailedList } from "./DetailedList";
import { SiteTile } from "../site/SiteTile";

/**
 * The dashboard (SPEC §9.2): a summary card, one card per block and the day
 * timeline (day and week ranges). In Detailed (lite, task 4.9) the blocks
 * come last, one per row, each with its full list.
 */
export function Dashboard({
  kind,
  day,
  isCurrent,
  level,
}: {
  kind: RangeKind;
  day: DayKey | null;
  /** Whether the range contains today ("Used today"). */
  isCurrent: boolean;
  level: DetailLevel;
}) {
  const { stats, live, error, query } = useDashboardStats(kind, day);
  const detailed = level === "detailed" ? query : null;
  // Live time per page only while Detailed is shown (task 4.10).
  const wantPages = level === "detailed";
  useEffect(() => {
    void liveSetDetail(wantPages).catch(() => undefined);
    return () => {
      if (wantPages) void liveSetDetail(false).catch(() => undefined);
    };
  }, [wantPages]);
  // Seconds only where time runs live: today's day view.
  const seconds = SHOW_LIVE_SECONDS && isCurrent && kind === "day";
  return (
    <>
      {error && <p className="error">{error}</p>}
      {isCurrent && <NowBar live={live} />}
      {stats && (
        <>
          <SummaryCard
            summary={stats.summary}
            label={isCurrent && kind === "day" ? "Used today" : "Used"}
            seconds={seconds}
          />
          {detailed && <TimelineCard days={stats.strips} />}
          <section
            className={detailed ? "blocks detailed" : "blocks"}
            aria-label="Blocks"
          >
            <BlockCard
              title="Browser"
              icon={icons.browser}
              totals={stats.blocks.browser}
              seconds={seconds}
              top={stats.sites}
              currentSite={stats.currentSite ?? null}
              moreNoun="sites"
              live={live}
              detailed={detailed}
              block="browser"
            />
            <BlockCard
              title="Games"
              icon={icons.games}
              totals={stats.blocks.games}
              games
              seconds={seconds}
              live={live}
              detailed={detailed}
              block="games"
            />
            <BlockCard
              title="Apps"
              icon={icons.apps}
              totals={stats.blocks.apps}
              seconds={seconds}
              live={live}
              detailed={detailed}
              block="apps"
            />
          </section>
          {!detailed && <TimelineCard days={stats.strips} />}
        </>
      )}
    </>
  );
}

/** A stacked bar of used-time parts in state colors; empty parts take no room. */
function StateBar({
  parts,
  thin = false,
}: {
  parts: readonly UsedPart[];
  thin?: boolean;
}) {
  return (
    <div
      className={thin ? "state-bar thin" : "state-bar"}
      role="img"
      aria-label={parts.map((p) => `${p.label} ${String(p.pct)}%`).join(", ")}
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

/**
 * Used time (active + passive + AFK), its bar and legend; away and desktop
 * time apart, not counted.
 */
function SummaryCard({
  summary,
  label,
  seconds,
}: {
  summary: ShownSummary;
  label: string;
  /** Show seconds (live on Today), else minutes. */
  seconds: boolean;
}) {
  // Under a minute every duration shows seconds anyway (SPEC §9.1).
  const unitMs = seconds || summary.used_ms < 60_000 ? 1000 : 60_000;
  const parts = usedParts(summary, {}, unitMs);
  const fmt = (ms: number) => formatDuration(ms, { seconds });
  return (
    <section className="card summary" aria-label="Summary">
      <div className="summary-total">
        <div className="label">{label}</div>
        <div className="big">{fmt(summary.used_ms)}</div>
        <div className="label">Away {fmt(summary.away_ms)}, not counted</div>
        <div
          className="label"
          title="No app in front: desktop, taskbar or a minimized window."
        >
          Desktop {fmt(summary.desktop_ms)}, not counted
        </div>
      </div>
      <div className="summary-states">
        <StateBar parts={parts} />
        <ul className="legend">
          {parts.map((p) => (
            <li key={p.className}>
              <span className="legend-name">
                <span className={`swatch ${p.className}`} />
                {p.label}
              </span>
              <span className="legend-value">
                {fmt(p.shownMs)} <span className="pct">{p.pct}%</span>
              </span>
            </li>
          ))}
        </ul>
      </div>
    </section>
  );
}

/**
 * A block's big number: used time, or for Games played (active) time with
 * the open (used) time beside it (owner's choice, task 3.5.2).
 */
function BlockCard({
  title,
  icon,
  totals,
  games = false,
  seconds,
  top,
  currentSite = null,
  moreNoun,
  live,
  detailed,
  block,
}: {
  title: string;
  icon: ReactNode;
  totals: ShownBlockTotals;
  games?: boolean;
  /** Show seconds (live on Today), else minutes. */
  seconds: boolean;
  /** Top entries listed under the number (Browser: sites, task 4.6). */
  top?: Top | null;
  /** The listed site in front now: its row ticks with seconds. */
  currentSite?: string | null;
  /** "+ N more <noun>". */
  moreNoun?: string;
  live: Live | null;
  /** Detailed: the query its full list follows (task 4.9). */
  detailed: StatsQuery | null;
  block: Block;
}) {
  const fmt = (ms: number) => formatDuration(ms, { seconds });
  return (
    <article className="card block">
      <h2>
        {icon}
        {title}
      </h2>
      <div className="big">
        {fmt(games ? totals.active_ms : totals.used_ms)}
      </div>
      {games && totals.used_ms > 0 && (
        <StateBar thin parts={usedParts(totals, { active: "Played" })} />
      )}
      <div className="label">
        {games ? `played · open ${fmt(totals.used_ms)}` : "used"}
      </div>
      {detailed ? (
        <DetailedList
          key={detailed.key}
          query={detailed}
          block={block}
          live={live}
          seconds={seconds}
        />
      ) : (
        top !== undefined && (
          <TopList
            top={top}
            noun={moreNoun ?? "more"}
            current={seconds ? currentSite : null}
          />
        )
      )}
    </article>
  );
}

/**
 * A block's top entries with bars scaled to the largest, and "+ N more"
 * (task 4.6). Stored + live time (task 4.10): only the site in front
 * (`current`, on Today) ticks, with seconds; the others stay still.
 */
function TopList({
  top,
  noun,
  current,
}: {
  top: Top | null;
  noun: string;
  current: string | null;
}) {
  const { rows, more } = topRows(top, TOP_SITES);
  if (rows.length === 0) return null;
  return (
    <>
      <ul className="top-list">
        {rows.map((r) => (
          <li key={r.id}>
            <div className="top-row">
              <SiteTile tile={r.tile} />
              <span className="top-name" title={r.label}>
                {r.label}
              </span>
              <span className="top-time">
                {formatDuration(r.usedMs, {
                  seconds: current !== null && r.id === `site:${current}`,
                })}
              </span>
            </div>
            <div className="top-bar">
              <span style={{ width: `${String(r.pct)}%` }} />
            </div>
          </li>
        ))}
      </ul>
      {more > 0 && (
        <div className="top-more">
          + {more} more {noun}
        </div>
      )}
    </>
  );
}
