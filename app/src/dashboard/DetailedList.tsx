import { useCallback, useMemo, useState } from "react";
import { statsTop, type Block, type Top } from "../api";
import { SiteTile } from "../site/SiteTile";
import { DETAIL_PAGE } from "./detail";
import { CardError, useCard, useDashboardView } from "./DashboardView";
import { DetailedRow } from "./DetailedRow";
import { nowRow, topWithLive } from "./live";
import { ShowMore } from "./ShowMore";
import { topRows } from "./top";
import type { CardQuery } from "./useCardStats";
import { useLiveSelect } from "./useLive";
import { FILTER_LIMIT, inState } from "./stateFilter";
import { useOneRow } from "./useOneRow";

/** The block's entries, `limit` of them, with their live time. */
function listQuery(block: Block, limit: number): CardQuery<Top, Top> {
  return {
    fetch: (range, until) => statsTop(range, block, limit, until),
    rangeTo: (t) => t.range.to_ms,
    combine: (t, live) => topWithLive(t, live, block).top,
  };
}

/**
 * Detailed lite (task 4.9, SPEC §9.2): a block's entries for the range,
 * most used first, 20 at a time. Sites open to their pages/videos, apps to
 * their window titles; games show played and AFK time. The list has its own
 * query; every row adds its live time (tasks 4.10, F.1.1), so the one in
 * front ticks; with the seconds setting every row shows seconds.
 */
export function DetailedList({ block }: { block: Block }) {
  const { isToday, only } = useDashboardView();
  const [limit, setLimit] = useState(DETAIL_PAGE);
  // One state can put other entries first: then all of them are asked for.
  const asked = only ? FILTER_LIMIT : limit;
  const query = useMemo(() => listQuery(block, asked), [block, asked]);
  const { value, error } = useCard(query, { extra: String(asked) });
  const top = value && inState(value, only);
  const { oneRow, setOneRow } = useOneRow();
  // The row in front, highlighted (Today only, task 4.10.4).
  const now = useLiveSelect(
    useCallback((s) => nowRow(s.live, isToday), [isToday]),
  );
  if (top === null) return <CardError error={error} />;
  const { rows } = topRows(top, limit);
  if (rows.length === 0) return <p className="label">Nothing in this range.</p>;
  return (
    <>
      <ul className="top-list detailed-list">
        {rows.map((r, i) => (
          <DetailedRow
            key={r.id}
            block={block}
            entry={top.entries[i]}
            label={r.label}
            tile={<SiteTile tile={r.tile} />}
            pct={r.pct}
            oneRow={oneRow.has(r.id)}
            onOneRow={(on) => {
              setOneRow(r.id, on);
            }}
            nowPage={
              now?.block === block && now.key === r.id ? now.page : undefined
            }
          />
        ))}
      </ul>
      <ShowMore
        shown={rows.length}
        total={top.total}
        onMore={() => {
          setLimit((l) => l + DETAIL_PAGE);
        }}
      />
      <CardError error={error} />
    </>
  );
}
