import { useEffect, useMemo, useState } from "react";
import { liveSetDetail, settingsGet, settingsSet, type DayKey } from "../api";
import { MANIFESTS } from "../modules";
import type { RangeKind } from "../range";
import type { DashboardArea } from "../shell/manifest";
import { useModules } from "../shell/ModulesContext";
import { dashboardCards } from "../shell/modules";
import type { DetailLevel } from "../shell/TopBar";
import { DashboardViewProvider } from "./DashboardView";
import { Guide } from "./Guide";
import { NowBar } from "./NowBar";
import { TroubleBanner } from "./TroubleBanner";
import { LiveProvider } from "./useLive";
import "./cards.css";
import "./blocks.css";
import "./timeline.css";
import "./nowbar.css";

/** The areas in order. */
const AREAS: DashboardArea[] = ["summary", "timeline", "blocks", "after"];

/**
 * What the dashboard takes from the settings: "Show seconds" (task 4.10.1)
 * and whether "How to read this page" still shows.
 */
function useDashboardSettings() {
  const [seconds, setSeconds] = useState(false);
  const [guide, setGuide] = useState(false);
  useEffect(() => {
    let cancelled = false;
    settingsGet().then(
      (s) => {
        if (cancelled) return;
        setSeconds(s["dashboard.show_seconds"]);
        setGuide(s["ui.guide"]);
      },
      () => undefined,
    );
    return () => {
      cancelled = true;
    };
  }, []);
  const dismissGuide = () => {
    setGuide(false);
    void settingsSet({ "ui.guide": false }).catch(() => undefined);
  };
  return { seconds, guide, dismissGuide };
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
 * The dashboard (SPEC §9.2): the cards the modules' manifests bring, by area,
 * each with its own query. A card of a module that is off stays while the
 * range holds its time. In Detailed (lite, task 4.9) the blocks come last,
 * one per row, each with its full list.
 */
export function Dashboard(props: {
  kind: RangeKind;
  day: DayKey | null;
  /** Whether the range contains today ("Used today"). */
  isCurrent: boolean;
  level: DetailLevel;
}) {
  const { kind, day, isCurrent, level } = props;
  const detailed = level === "detailed";
  useDetailFlag(detailed);
  const { seconds, guide, dismissGuide } = useDashboardSettings();
  const isToday = isCurrent && kind === "day";
  const view = useMemo(
    () => ({ kind, day, isToday, seconds, detailed }),
    [kind, day, isToday, seconds, detailed],
  );
  return (
    <LiveProvider>
      <DashboardViewProvider value={view}>
        <TroubleBanner />
        {guide && <Guide onDone={dismissGuide} />}
        {isCurrent && <NowBar />}
        <Areas detailed={detailed} />
      </DashboardViewProvider>
    </LiveProvider>
  );
}

function Areas({ detailed }: { detailed: boolean }) {
  const { modules } = useModules();
  return AREAS.map((area) => {
    const cards = dashboardCards(MANIFESTS, modules, area);
    if (cards.length === 0) return null;
    const items = cards.map(({ id, Card, off }) => <Card key={id} off={off} />);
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
