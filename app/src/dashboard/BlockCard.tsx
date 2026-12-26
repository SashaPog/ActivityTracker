import type { ReactNode } from "react";
import type { Block } from "../api";
import { BlockView } from "./BlockView";
import { BlockMenu } from "./BlockMenu";
import { useBlockLevel } from "./useBlockLevels";
import { blockQuery, MOST_ROWS, TOP_ROWS } from "./cardQueries";
import {
  CardError,
  DashboardViewProvider,
  useCard,
  useDashboardView,
} from "./DashboardView";
import { DetailedList } from "./DetailedList";
import { useMemo } from "react";
import { BlockList } from "./BlockList";

/**
 * A block's card with its own query. In compact view the list under the
 * number is the block's top entries, or `children`; in Detailed it is the
 * block's full list. `off`: the block's module is off, so the card is
 * there only while the range still holds its time.
 */
export function BlockCard(props: {
  block: Block;
  title: string;
  icon: ReactNode;
  games?: boolean;
  off?: boolean;
  children?: ReactNode;
}) {
  const { block, title, icon, games = false, off = false, children } = props;
  const view = useDashboardView();
  const own = useBlockLevel(block);
  const detailed = own.level === "detailed";
  const rows = own.level === "intermediate" ? MOST_ROWS : TOP_ROWS;
  const query = useMemo(() => blockQuery(block), [block]);
  const { value, error } = useCard(query);
  if (value === null) return <CardError error={error} />;
  if (off && value.used_ms === 0) return null;
  return (
    <BlockView
      title={title}
      icon={icon}
      totals={value}
      games={games}
      seconds={view.seconds}
      controls={{
        onExpand: own.expand,
        menu: <BlockMenu title={title} own={own} />,
      }}
    >
      {own.locked && (
        <button type="button" className="control" onClick={own.unlock}>
          Show details
        </button>
      )}
      <DashboardViewProvider value={{ ...view, detailed, rows }}>
        {detailed ? (
          <DetailedList block={block} />
        ) : (
          (children ?? <BlockList block={block} />)
        )}
      </DashboardViewProvider>
    </BlockView>
  );
}
