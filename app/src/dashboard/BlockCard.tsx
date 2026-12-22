import type { ReactNode } from "react";
import type { Block } from "../api";
import { BlockView } from "./BlockView";
import { blockQuery } from "./cardQueries";
import { CardError, useCard, useDashboardView } from "./DashboardView";
import { DetailedList } from "./DetailedList";
import { useMemo } from "react";

/**
 * A block's card with its own query. In compact view `children` are the
 * list under the number (the Browser block's top sites); in Detailed it is
 * the block's full list. `off`: the block's module is off, so the card is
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
  const { seconds, detailed } = useDashboardView();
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
      seconds={seconds}
    >
      {detailed ? <DetailedList block={block} /> : children}
    </BlockView>
  );
}
