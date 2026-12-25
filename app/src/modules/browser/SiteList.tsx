import { BlockList } from "../../dashboard/BlockList";
import { hasSites } from "../../dashboard/top";

/**
 * The Browser block's top sites (task 4.6), and a hint while no extension has
 * reported any site (task 5.9).
 */
export function SiteList() {
  return (
    <BlockList
      block="browser"
      below={(top) =>
        !hasSites(top) && (
          <p className="settings-hint">
            Sites show here with the browser extension: Settings → Tracking.
          </p>
        )
      }
    />
  );
}
