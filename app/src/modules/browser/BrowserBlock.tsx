import { BlockCard } from "../../dashboard/BlockCard";
import { icons } from "../../shell/icons";
import type { CardContext } from "../../shell/manifest";

/** The Browser block: used time and the top sites (task 4.6). */
export function BrowserBlock({ ctx }: { ctx: CardContext }) {
  return (
    <BlockCard
      ctx={ctx}
      block="browser"
      title="Browser"
      icon={icons.browser}
      totals={ctx.stats.blocks.browser}
      top={ctx.stats.sites}
      moreNoun="sites"
    />
  );
}
