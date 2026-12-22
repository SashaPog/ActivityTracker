import { useCallback } from "react";
import { sitesQuery } from "../../dashboard/cardQueries";
import { useCard, useDashboardView } from "../../dashboard/DashboardView";
import { nowRow } from "../../dashboard/live";
import { hasSites } from "../../dashboard/top";
import { TopList } from "../../dashboard/TopList";
import { useLiveSelect } from "../../dashboard/useLive";

/**
 * The Browser block's top sites with their own query (task 4.6): the site in
 * front ticks and has the "Now" mark; and a hint while no extension has
 * reported any site (task 5.9).
 */
export function SiteList() {
  const { seconds, isToday } = useDashboardView();
  const { value } = useCard(sitesQuery);
  const nowKey = useLiveSelect(
    useCallback(
      (s) => {
        const row = nowRow(s.live, isToday);
        return row?.block === "browser" ? row.key : null;
      },
      [isToday],
    ),
  );
  if (value === null) return null;
  return (
    <>
      <TopList top={value.top} noun="sites" seconds={seconds} nowKey={nowKey} />
      {!hasSites(value.top) && (
        <p className="settings-hint">
          Sites show here with the browser extension: Settings → Tracking.
        </p>
      )}
    </>
  );
}
