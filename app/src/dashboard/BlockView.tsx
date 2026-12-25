import type { ReactNode } from "react";
import { formatDuration } from "../format";
import type { ShownBlockTotals } from "./live";
import { StateBar } from "./StateBar";
import { usedParts } from "./summary";

/**
 * A block's big number: used time, or for Games played (active) time with
 * the open (used) time beside it (owner's choice, task 3.5.2).
 */
export function BlockView(props: {
  title: string;
  icon: ReactNode;
  totals: ShownBlockTotals;
  games: boolean;
  /** Show seconds (dashboard setting), else minutes. */
  seconds: boolean;
  /** The list under the number. */
  children?: ReactNode;
}) {
  const { title, icon, totals, games, seconds, children } = props;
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
      <div className={games ? "label" : "label plain"}>
        {games ? `played · open ${fmt(totals.used_ms)}` : "used"}
      </div>
      {children}
    </article>
  );
}
