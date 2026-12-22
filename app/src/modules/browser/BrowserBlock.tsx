import { BlockCard } from "../../dashboard/BlockCard";
import { icons } from "../../shell/icons";
import { SiteList } from "./SiteList";

/** The Browser block: used time and the top sites (task 4.6). */
export function BrowserBlock({ off }: { off: boolean }) {
  return (
    <BlockCard block="browser" title="Browser" icon={icons.browser} off={off}>
      <SiteList />
    </BlockCard>
  );
}
