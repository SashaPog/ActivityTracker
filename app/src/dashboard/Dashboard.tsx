import { useEffect, useState, type ReactNode } from "react";
import {
  liveSetDetail,
  settingsGet,
  type Background,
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

import { TimelineCard } from "./TimelineCard";
import { hasSites, topRows } from "./top";
import {
  TOP_SITES,
  useDashboardStats,
  type StatsQuery,
} from "./useDashboardStats";
import { DetailedList } from "./DetailedList";
import { nowRow, type NowRow } from "./live";
import { NowPill, nowClass } from "./NowPill";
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
  // The row in front gets the "Now" highlight, Today only (task 4.10.4).
  const now = nowRow(live, isCurrent && kind === "day");
  // Live time per page only while Detailed is shown (task 4.10).
  const wantPages = level === "detailed";
  useEffect(() => {
    void liveSetDetail(wantPages).catch(() => undefined);
    return () => {
      if (wantPages) void liveSetDetail(false).catch(() => undefined);
    };
  }, [wantPages]);
  // Settings → General → "Show seconds" (task 4.10.1, default on): every
  // duration on the dashboard shows seconds; off: minutes.
  const [seconds, setSeconds] = useState(true);
  useEffect(() => {
    let cancelled = false;
    settingsGet().then(
      (s) => {
        if (!cancelled) setSeconds(s["dashboard.show_seconds"]);
      },
      () => undefined,
    );
    return () => {
      cancelled = true;
    };
  }, []);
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
              moreNoun="sites"
              live={live}
              now={now}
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
              now={now}
              detailed={detailed}
              block="games"
            />
            <BlockCard
              title="Apps"
              icon={icons.apps}
              totals={stats.blocks.apps}
              seconds={seconds}
              live={live}
              now={now}
              detailed={detailed}
              block="apps"
            />
          </section>
          {!detailed && <TimelineCard days={stats.strips} />}
          {stats.background && (
            <BackgroundCard background={stats.background} seconds={seconds} />
          )}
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
  /** Show seconds (dashboard setting), else minutes. */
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
 * What played beside the window in front (SPEC §3.3, task 5.7). Not part of
 * used time, so it stands apart; nothing is shown without any.
 */
function BackgroundCard({
  background,
  seconds,
}: {
  background: Background;
  seconds: boolean;
}) {
  const { watch_ms, audio_ms } = background;
  if (watch_ms === 0 && audio_ms === 0) return null;
  const fmt = (ms: number) => formatDuration(ms, { seconds });
  return (
    <section className="card background" aria-label="Background">
      <div className="background-head">
        <h2>In the background</h2>
        <div className="label">Not counted in used time</div>
      </div>
      <dl>
        <div title="A video you can see beside the window in front, also without sound.">
          <dt className="label">Watching</dt>
          <dd>{fmt(watch_ms)}</dd>
        </div>
        <div title="Sound without a visible video: music apps, background tabs, covered or minimized windows.">
          <dt className="label">Listening</dt>
          <dd>{fmt(audio_ms)}</dd>
        </div>
      </dl>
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
  moreNoun,
  live,
  now,
  detailed,
  block,
}: {
  title: string;
  icon: ReactNode;
  totals: ShownBlockTotals;
  games?: boolean;
  /** Show seconds (dashboard setting), else minutes. */
  seconds: boolean;
  /** Top entries listed under the number (Browser: sites, task 4.6). */
  top?: Top | null;
  /** "+ N more <noun>". */
  moreNoun?: string;
  live: Live | null;
  /** The row in front (Today only, task 4.10.4). */
  now: NowRow | null;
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
          now={now}
        />
      ) : (
        top !== undefined && (
          <TopList
            top={top}
            noun={moreNoun ?? "more"}
            seconds={seconds}
            nowKey={now?.block === block ? now.key : null}
          />
        )
      )}
      {!detailed && top && !hasSites(top) && (
        <p className="settings-hint">
          Sites show here with the browser extension: Settings → Tracking.
        </p>
      )}
    </article>
  );
}

/**
 * A block's top entries with bars scaled to the largest, and "+ N more"
 * (task 4.6). Stored + live time (task 4.10): the site in front ticks;
 * the others stay still. Seconds per the dashboard setting (4.10.1).
 */
function TopList({
  top,
  noun,
  seconds,
  nowKey,
}: {
  top: Top | null;
  noun: string;
  seconds: boolean;
  /** The row in front (`TopEntry.id`), highlighted. */
  nowKey: string | null;
}) {
  const { rows, more } = topRows(top, TOP_SITES);
  if (rows.length === 0) return null;
  return (
    <>
      <ul className="top-list">
        {rows.map((r) => (
          <li key={r.id} className={nowClass(r.id === nowKey)}>
            <div className="top-row">
              <SiteTile tile={r.tile} />
              <span className="top-name" title={r.label}>
                {r.label}
              </span>
              {r.id === nowKey && <NowPill />}
              <span className="top-time">
                {formatDuration(r.usedMs, { seconds })}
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
