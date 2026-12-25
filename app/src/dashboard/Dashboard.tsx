import { useEffect, useMemo, type ReactNode } from "react";
import { liveSetDetail, type DayKey } from "../api";
import type { RangeKind } from "../range";
import type { DetailLevel } from "../shell/TopBar";
import { DashboardViewProvider } from "./DashboardView";
import { Guide } from "./Guide";
import { Classic, Ledger } from "./Layouts";
import { NowBar } from "./NowBar";
import { TroubleBanner } from "./TroubleBanner";
import { useDashboardSettings } from "./useDashboardSettings";
import { LiveProvider } from "./useLive";
import { useMediaQuery } from "./useMediaQuery";
import "./cards.css";
import "./blocks.css";
import "./timeline.css";
import "./nowbar.css";
import "./ledger.css";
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
  const { layout, guide, calm, setGuide } = props.settings;
  if (layout === null) return null;
  const hints = guide ? (
    <Guide
      layout={layout}
      onDone={() => {
        setGuide(false);
      }}
    />
  ) : null;
  if (layout === "classic") {
    return <Classic calm={calm} guide={hints} now={props.now} />;
  }
  return (
    <Ledger
      calm={calm}
      guide={hints}
      now={props.now}
      today={props.today}
      onOpenDay={props.onOpenDay}
      onShowGuide={
        guide
          ? null
          : () => {
              setGuide(true);
            }
      }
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
  useDetailFlag(detailed);
  const settings = useDashboardSettings();
  const { seconds } = settings;
  const wide = useMediaQuery(WIDE);
  const isToday = isCurrent && kind === "day";
  const view = useMemo(
    () => ({ kind, day, isToday, seconds, detailed }),
    [kind, day, isToday, seconds, detailed],
  );
  const now = isCurrent ? <NowBar /> : null;
  return (
    <LiveProvider>
      <DashboardViewProvider value={view}>
        {props.header?.(wide ? now : null)}
        <TroubleBanner />
        <Design
          settings={settings}
          now={wide ? null : now}
          today={props.today ?? null}
          onOpenDay={props.onOpenDay ?? (() => undefined)}
        />
      </DashboardViewProvider>
    </LiveProvider>
  );
}
