import type { ReactNode } from "react";
import { formatDuration, STATE_LABELS } from "../format";
import type { ShownBlockTotals } from "./live";
import { StateBar } from "./StateBar";
import type { StateOnly } from "./stateFilter";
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
  /** The one state the number counts, or all of them. */
  only?: StateOnly | null;
  /** The list under the number. */
  children?: ReactNode;
  /** A click on the title, and the block's menu. */
  controls?: { onExpand?: () => void; menu?: ReactNode };
}) {
  const { title, icon, totals, games, seconds, children, controls } = props;
  const { only } = props;
  const fmt = (ms: number) => formatDuration(ms, { seconds });
  return (
    <article className="card block">
      <h2>
        {icon}
        <Title title={title} onExpand={controls?.onExpand} />
        {controls?.menu}
      </h2>
      {only ? (
        <>
          <div className="big">{fmt(totals[`${only}_ms`])}</div>
          <div className="label plain">{STATE_LABELS[only]} only</div>
        </>
      ) : (
        <AllTime totals={totals} games={games} fmt={fmt} />
      )}
      {children}
    </article>
  );
}

/** The number with all states in it. */
function AllTime(props: {
  totals: ShownBlockTotals;
  games: boolean;
  fmt: (ms: number) => string;
}) {
  const { totals, games, fmt } = props;
  return (
    <>
      <div className="big">
        {fmt(games ? totals.active_ms : totals.used_ms)}
      </div>
      {games && totals.used_ms > 0 && (
        <StateBar thin parts={usedParts(totals, { active: "Played" })} />
      )}
      <div className={games ? "label" : "label plain"}>
        {games ? `played · open ${fmt(totals.used_ms)}` : "used"}
      </div>
    </>
  );
}

function Title(props: { title: string; onExpand?: () => void }) {
  if (!props.onExpand) return props.title;
  return (
    <button
      type="button"
      className="block-title"
      title="Show more, or less again, of this block"
      onClick={props.onExpand}
    >
      {props.title}
    </button>
  );
}
