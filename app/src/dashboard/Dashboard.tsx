import { useEffect, useState } from "react";
import { liveSetDetail, settingsGet, type DayKey } from "../api";
import { MANIFESTS } from "../modules";
import type { RangeKind } from "../range";
import type { CardContext, DashboardArea } from "../shell/manifest";
import { useModules } from "../shell/ModulesContext";
import { dashboardCards } from "../shell/modules";
import type { DetailLevel } from "../shell/TopBar";
import { nowRow, type ShownStats } from "./live";
import { NowBar } from "./NowBar";
import { useDashboardStats } from "./useDashboardStats";

/** The areas in order; in Detailed the timeline comes before the blocks. */
function areasOf(detailed: boolean): DashboardArea[] {
  return detailed
    ? ["summary", "timeline", "blocks", "after"]
    : ["summary", "blocks", "timeline", "after"];
}

/** Settings → General → "Show seconds" (task 4.10.1, default on). */
function useShowSeconds(): boolean {
  const [seconds, setSeconds] = useState(true);
  useEffect(() => {
    let cancelled = false;
    settingsGet().then(
      (s) => {
        if (!cancelled) setSeconds(s["dashboard.show_seconds"]);
      },
      () => undefined,
    );
    return () => {
      cancelled = true;
    };
  }, []);
  return seconds;
}

/** Live time per page only while Detailed is shown (task 4.10). */
function useDetailFlag(wantPages: boolean) {
  useEffect(() => {
    void liveSetDetail(wantPages).catch(() => undefined);
    return () => {
      if (wantPages) void liveSetDetail(false).catch(() => undefined);
    };
  }, [wantPages]);
}

/**
 * The dashboard (SPEC §9.2): the cards the modules' manifests bring, by area.
 * A card of a module that is off stays while the range holds its time. In
 * Detailed (lite, task 4.9) the blocks come last, one per row, each with its
 * full list.
 */
export function Dashboard(props: {
  kind: RangeKind;
  day: DayKey | null;
  /** Whether the range contains today ("Used today"). */
  isCurrent: boolean;
  level: DetailLevel;
}) {
  const { kind, day, isCurrent, level } = props;
  const { stats, live, error, query } = useDashboardStats(kind, day);
  const isToday = isCurrent && kind === "day";
  const detailedQuery = level === "detailed" ? query : null;
  useDetailFlag(level === "detailed");
  const seconds = useShowSeconds();
  return (
    <>
      {error && <p className="error">{error}</p>}
      {isCurrent && <NowBar live={live} />}
      {stats && (
        <Areas
          stats={stats}
          ctx={{
            stats,
            live,
            seconds,
            isToday,
            detailed: detailedQuery,
            now: nowRow(live, isToday),
          }}
        />
      )}
    </>
  );
}

function Areas({ stats, ctx }: { stats: ShownStats; ctx: CardContext }) {
  const { modules } = useModules();
  const detailed = ctx.detailed !== null;
  return areasOf(detailed).map((area) => {
    const cards = dashboardCards(MANIFESTS, modules, stats, area);
    if (cards.length === 0) return null;
    const items = cards.map(({ id, Card }) => <Card key={id} ctx={ctx} />);
    if (area !== "blocks") return items;
    return (
      <section
        key={area}
        className={detailed ? "blocks detailed" : "blocks"}
        aria-label="Blocks"
      >
        {items}
      </section>
    );
  });
}
