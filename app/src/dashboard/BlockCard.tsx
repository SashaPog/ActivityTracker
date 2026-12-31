import type { ReactNode } from "react";
import type { Block } from "../api";
import { BlockView } from "./BlockView";
import { BlockMenu } from "./BlockMenu";
import { useBlockLevel } from "./useBlockLevels";
import { blockQuery } from "./cardQueries";
import {
  DashboardViewProvider,
  useCard,
  useArrangement,
  useDashboardView,
} from "./DashboardView";
import type { ShownBlockTotals } from "./live";
import { DetailedList } from "./DetailedList";
import { useMemo } from "react";
import { BlockList } from "./BlockList";
import { Bone, BoneRows, LoadingCard } from "../shell/Loading";
import { Empty } from "../shell/Empty";
import { noneWhen } from "./when";

/** What a block without time says, and what would bring some. */
const NONE: Record<Block, [string, string]> = {
  browser: [
    "No sites",
    "Sites show here with the browser extension: Settings → Tracking.",
  ],
  apps: ["No apps", "Every program you work in is listed here."],
  games: ["No games", "A game shows here once it is in front."],
};

type Head = { title: string; icon: ReactNode };

function LoadingBlock({ error, ...head }: Head & { error: string | null }) {
  return (
    <LoadingCard {...head} className="block" error={error}>
      <div className="big">
        <Bone />
      </div>
      <BoneRows />
    </LoadingCard>
  );
}

function EmptyBlock({ block, title, icon }: Head & { block: Block }) {
  const { kind, isCurrent } = useDashboardView();
  const [none, hint] = NONE[block];
  return (
    <section className="card block" aria-label={title}>
      <h2>
        {icon}
        {title}
      </h2>
      <Empty
        title={`${none} ${noneWhen(kind, isCurrent)}.`}
        hint={isCurrent ? hint : undefined}
      />
    </section>
  );
}

interface BlockProps extends Head {
  block: Block;
  games?: boolean;
  children?: ReactNode;
}

/** A block that holds time: its number, its menu and its list. */
function FullBlock(props: BlockProps & { totals: ShownBlockTotals }) {
  const { block, title, icon, totals, games = false, children } = props;
  const view = useDashboardView();
  const { number } = useArrangement();
  const own = useBlockLevel(block);
  const detailed = own.level === "detailed";
  return (
    <BlockView
      title={title}
      icon={icon}
      totals={totals}
      games={games}
      seconds={view.seconds}
      counts={{ number, only: (detailed && view.only) || null }}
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
      <DashboardViewProvider value={{ ...view, detailed }}>
        {detailed ? (
          <DetailedList block={block} />
        ) : (
          (children ?? <BlockList block={block} />)
        )}
      </DashboardViewProvider>
    </BlockView>
  );
}

/**
 * A block's card with its own query. In compact view the list under the
 * number is the block's top entries, or `children`; in Detailed it is the
 * block's full list. `off`: the block's module is off, so the card is
 * there only while the range still holds its time.
 */
export function BlockCard({
  off = false,
  ...props
}: BlockProps & { off?: boolean }) {
  const { block, title, icon } = props;
  const query = useMemo(() => blockQuery(block), [block]);
  const { value, error } = useCard(query);
  if (off && !value?.used_ms) return null;
  if (value === null)
    return <LoadingBlock title={title} icon={icon} error={error} />;
  if (value.used_ms === 0)
    return <EmptyBlock block={block} title={title} icon={icon} />;
  return <FullBlock {...props} totals={value} />;
}
