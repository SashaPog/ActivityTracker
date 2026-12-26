import { useEffect, useMemo, useState, type ReactNode } from "react";
import { liveSetDetail, type DayKey } from "../api";
import type { RangeKind } from "../range";
import type { DetailLevel } from "../shell/TopBar";
import { DashboardViewProvider } from "./DashboardView";
import { Classic, Ledger } from "./Layouts";
import { NowBar } from "./NowBar";
import type { StateOnly } from "./stateFilter";
import { StateFilterBar } from "./StateFilterBar";
import { BlockLevelsProvider, useBlockLevels } from "./useBlockLevels";
import { TroubleBanner } from "./TroubleBanner";
import { useDashboardSettings } from "./useDashboardSettings";
import { LiveProvider } from "./useLive";
import { useMediaQuery } from "./useMediaQuery";
import "./cards.css";
import "./blocks.css";
import "./timeline.css";
import "./nowbar.css";
import "./ledger.css";
import { MOST_ROWS, TOP_ROWS } from "./cardQueries";
import "./wide.css";

/** From here on what happens now moves into the header (`wide.css`). */
const WIDE = "(min-width: 1600px)";

/** Live time per page only while Detailed is shown (task 4.10). */
function useDetailFlag(wantPages: boolean) {
  useEffect(() => {
    void liveSetDetail(wantPages).catch(() => undefined);
    return () => {
      if (wantPages) void liveSetDetail(false).catch(() => undefined);
    };
  }, [wantPages]);
}

/** The design of the settings; nothing until it is known. */
function Design(props: {
  settings: ReturnType<typeof useDashboardSettings>;
  now: ReactNode;
  today: DayKey | null;
  onOpenDay: (day: DayKey) => void;
}) {
  const { layout, calm } = props.settings;
  if (layout === null) return null;
  if (layout === "classic") return <Classic calm={calm} now={props.now} />;
  return (
    <Ledger
      calm={calm}
      now={props.now}
      today={props.today}
      onOpenDay={props.onOpenDay}
    />
  );
}

/**
 * The dashboard (SPEC §9.2): the header, which stands still, and the design
 * of the settings, Ledger or Classic. Both place the same cards, which the
 * modules' manifests bring; each asks with its own query. A card of a module
 * that is off stays while the range holds its time.
 */
export function Dashboard(props: {
  kind: RangeKind;
  day: DayKey | null;
  today?: DayKey | null;
  /** Whether the range contains today ("At the PC today"). */
  isCurrent: boolean;
  level: DetailLevel;
  /** The header, given what stands in it in a wide window. */
  header?: (now: ReactNode) => ReactNode;
  onOpenDay?: (day: DayKey) => void;
}) {
  const { kind, day, isCurrent, level } = props;
  const detailed = level === "detailed";
  const blocks = useBlockLevels(level);
  useDetailFlag(blocks.anyDetailed);
  const settings = useDashboardSettings();
  const { seconds } = settings;
  const wide = useMediaQuery(WIDE);
  const isToday = isCurrent && kind === "day";
  const rows = level === "intermediate" ? MOST_ROWS : TOP_ROWS;
  const [state, setState] = useState<StateOnly | null>(null);
  const only = detailed ? state : null;
  const view = useMemo(
    () => ({ kind, day, isToday, seconds, detailed, rows, only }),
    [kind, day, isToday, seconds, detailed, rows, only],
  );
  const now = isCurrent ? <NowBar /> : null;
  return (
    <LiveProvider>
      <DashboardViewProvider value={view}>
        <BlockLevelsProvider value={blocks.levels}>
          {props.header?.(wide ? now : null)}
          <TroubleBanner />
          <StateFilterBar
            detailed={detailed}
            only={state}
            onChange={setState}
          />
          <Design
            settings={settings}
            now={wide ? null : now}
            today={props.today ?? null}
            onOpenDay={props.onOpenDay ?? (() => undefined)}
          />
        </BlockLevelsProvider>
        {blocks.prompt}
      </DashboardViewProvider>
    </LiveProvider>
  );
}
