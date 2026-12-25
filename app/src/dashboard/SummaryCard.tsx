import type { Block, Top } from "../api";
import type { RangeKind } from "../range";
import { formatDuration } from "../format";
import { blockTopQuery, summaryQuery } from "./cardQueries";
import { CardError, useCard, useDashboardView } from "./DashboardView";
import type { ShownSummary } from "./live";
import { usedParts, type UsedPart } from "./summary";
import { mostUsed } from "./top";

/** What each state means, in plain words. */
const MEANS: Record<UsedPart["className"], string> = {
  active: "you typed or used the mouse",
  passive: "a video or a call, hands off",
  afk: "left open, nobody there",
  pending: "no input yet: AFK if it goes on",
};

/** The one big number: always with its seconds, smaller (SPEC §9.1). */
function MainNumber({ ms }: { ms: number }) {
  const text = formatDuration(ms, { seconds: true });
  const parts = /^(.*) (\d+\u00a0s)$/.exec(text);
  const [words, sec] = parts ? [parts[1], parts[2]] : [text, null];
  return (
    <div className="lead-num">
      {words}
      {sec !== null && <small> {sec}</small>}
    </div>
  );
}

/** The top entry of the three blocks, or nothing while there is none. */
function MostOfIt({ seconds }: { seconds: boolean }) {
  const tops = [useTop("browser"), useTop("apps"), useTop("games")];
  const most = mostUsed(tops);
  if (most === null) return null;
  return (
    <p className="most">
      Most of it: <b>{most.label}</b>,{" "}
      {formatDuration(most.usedMs, { seconds })}
    </p>
  );
}

/** A block's top entries with their live time, the same ask as its list. */
function useTop(block: Block): Top | null {
  return useCard(blockTopQuery(block)).value?.top ?? null;
}

/** The states of used time as a table: what each means, bar, time, share. */
function StateTable({
  parts,
  fmt,
}: {
  parts: readonly UsedPart[];
  fmt: (ms: number) => string;
}) {
  return (
    <table className="sum">
      <tbody>
        {parts.map((p) => (
          <tr key={p.className}>
            <th scope="row">
              <span className={`swatch ${p.className}`} />
              {p.label}
              <small>{MEANS[p.className]}</small>
            </th>
            <td className="sum-bar" aria-hidden="true">
              <span
                className={p.className}
                style={{ width: `${String(p.pct)}%` }}
              />
            </td>
            <td>{fmt(p.shownMs)}</td>
            <td className="sum-pct">{p.pct}%</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/**
 * Used time (active + passive + AFK), what most of it went to and its states;
 * away and desktop time apart, not counted.
 */
function SummaryView({
  summary,
  when,
  seconds,
}: {
  summary: ShownSummary;
  when: string;
  /** Show seconds (dashboard setting), else minutes. */
  seconds: boolean;
}) {
  // Under a minute every duration shows seconds anyway (SPEC §9.1).
  const unitMs = seconds || summary.used_ms < 60_000 ? 1000 : 60_000;
  const parts = usedParts(summary, {}, unitMs);
  const fmt = (ms: number) => formatDuration(ms, { seconds });
  return (
    <section className="card summary" aria-label="Summary">
      <h2>At the PC {when}</h2>
      <MainNumber ms={summary.used_ms} />
      <MostOfIt seconds={seconds} />
      <StateTable parts={parts} fmt={fmt} />
      <p
        className="not-counted"
        title={`Away ${fmt(summary.away_ms)} · desktop ${fmt(summary.desktop_ms)} (no app in front)`}
      >
        Not counted: {fmt(summary.away_ms + summary.desktop_ms)} with the PC
        locked, asleep or on the empty desktop.
      </p>
    </section>
  );
}

/** What the summary's header says after "At the PC". */
function whenText(kind: RangeKind, isToday: boolean): string {
  if (kind !== "day") return `this ${kind}`;
  return isToday ? "today" : "this day";
}

/** The summary card with its own query. */
export function SummaryCard() {
  const { kind, isToday, seconds } = useDashboardView();
  const { value, error } = useCard(summaryQuery);
  if (value === null) return <CardError error={error} />;
  const when = whenText(kind, isToday);
  return <SummaryView summary={value} when={when} seconds={seconds} />;
}
