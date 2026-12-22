import type { ReactNode } from "react";
import type { Block, Top } from "../api";
import { formatDuration } from "../format";
import type { CardContext } from "../shell/manifest";
import { DetailedList } from "./DetailedList";
import type { ShownBlockTotals } from "./live";
import { StateBar } from "./StateBar";
import { usedParts } from "./summary";
import { hasSites } from "./top";
import { TopList } from "./TopList";

/**
 * A block's big number: used time, or for Games played (active) time with
 * the open (used) time beside it (owner's choice, task 3.5.2).
 */
export function BlockCard(props: {
  ctx: CardContext;
  block: Block;
  title: string;
  icon: ReactNode;
  totals: ShownBlockTotals;
  games?: boolean;
  /** Top entries listed under the number (Browser: sites, task 4.6). */
  top?: Top | null;
  /** "+ N more <noun>". */
  moreNoun?: string;
}) {
  const { ctx, block, title, icon, totals, games = false, top } = props;
  const { seconds, live, now, detailed } = ctx;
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
            noun={props.moreNoun ?? "more"}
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
