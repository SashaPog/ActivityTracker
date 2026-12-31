import { useCallback, useMemo, type ReactNode } from "react";
import type { Block, Top } from "../api";
import { blockTopQuery, TOP_ROWS } from "./cardQueries";
import { useCard, useDashboardView } from "./DashboardView";
import { nowRow } from "./live";
import { MoreList } from "../shell/MoreList";
import { BoneRows } from "../shell/Loading";
import { Searched } from "../shell/Searched";
import { searched } from "./top";
import { listQuery } from "./DetailedList";
import { FILTER_LIMIT } from "./stateFilter";
import { NOUNS, TopList } from "./TopList";
import { useLiveSelect } from "./useLive";

/** Every entry of a block, in the window of "+ N more". */
function AllTop({ block }: { block: Block }) {
  const { seconds } = useDashboardView();
  const query = useMemo(() => listQuery(block, FILTER_LIMIT), [block]);
  const { value } = useCard(query, { extra: "all" });
  return (
    <Searched>
      {(text) => {
        const top = value && searched(value, text);
        if (top?.entries.length === 0 && text !== "") {
          return <p className="label">Nothing found.</p>;
        }
        return (
          <TopList
            top={top}
            noun={NOUNS[block]}
            seconds={seconds}
            nowKey={null}
            limit={FILTER_LIMIT}
          />
        );
      }}
    </Searched>
  );
}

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
  if (value === null) return <BoneRows />;
  return (
    <>
      <TopList
        top={value.top}
        noun={NOUNS[block]}
        seconds={seconds}
        nowKey={nowKey}
        limit={TOP_ROWS}
        moreList={(label) => (
          <MoreList label={label} title={`All ${NOUNS[block]}`}>
            <AllTop block={block} />
          </MoreList>
        )}
      />
      {below?.(value.top)}
    </>
  );
}
