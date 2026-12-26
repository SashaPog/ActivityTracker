import { useCallback, type ReactNode } from "react";
import type { Block, Top } from "../api";
import { blockTopQuery, TOP_ROWS } from "./cardQueries";
import { useCard, useDashboardView } from "./DashboardView";
import { nowRow } from "./live";
import { TopList } from "./TopList";
import { useLiveSelect } from "./useLive";

const NOUNS: Record<Block, string> = {
  browser: "sites",
  apps: "apps",
  games: "games",
};

/**
 * A block's top entries in Compact, with their own query: the row in front
 * ticks and has the "Now" mark. `below` adds a line under the list.
 */
export function BlockList({
  block,
  below,
}: {
  block: Block;
  below?: (top: Top) => ReactNode;
}) {
  const { seconds, isToday } = useDashboardView();
  const { value } = useCard(blockTopQuery(block));
  const nowKey = useLiveSelect(
    useCallback(
      (s) => {
        const row = nowRow(s.live, isToday);
        return row?.block === block ? row.key : null;
      },
      [block, isToday],
    ),
  );
  if (value === null) return null;
  return (
    <>
      <TopList
        top={value.top}
        noun={NOUNS[block]}
        games={block === "games"}
        seconds={seconds}
        nowKey={nowKey}
        limit={TOP_ROWS}
      />
      {below?.(value.top)}
    </>
  );
}
