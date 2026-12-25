import { useState, type ReactNode, type WheelEvent } from "react";
import type { DayKey } from "../api";
import { MANIFESTS } from "../modules";
import type { DashboardArea } from "../shell/manifest";
import { useModules } from "../shell/ModulesContext";
import { dashboardCards } from "../shell/modules";
import { useDashboardView } from "./DashboardView";
import { DayRail } from "./DayRail";
import { DaysRail } from "./DaysRail";
import { StretchCard } from "./StretchCard";

/** Ledger's order of the blocks (SPEC §9.2). */
const LEDGER_BLOCKS = ["browser", "apps", "games"];

/** The cards of one area, in the manifests' order or in `order`. */
function Area({ area, order }: { area: DashboardArea; order?: string[] }) {
  const { modules } = useModules();
  const { detailed } = useDashboardView();
  const cards = dashboardCards(MANIFESTS, modules, area);
  if (cards.length === 0) return null;
  if (order) cards.sort((a, b) => order.indexOf(a.id) - order.indexOf(b.id));
  const items = cards.map(({ id, Card, off }) => <Card key={id} off={off} />);
  if (area !== "blocks") return items;
  return (
    <section
      className={detailed ? "blocks detailed" : "blocks"}
      aria-label="Blocks"
    >
      {items}
    </section>
  );
}

/** One flow: now, the summary, the day strip, the blocks, the background. */
export function Classic({
  calm,
  guide,
  now,
}: {
  calm: boolean;
  guide: ReactNode;
  now: ReactNode;
}) {
  return (
    <div className="dash classic" data-calm={calm || undefined}>
      {guide}
      {now}
      <Area area="summary" />
      <Area area="timeline" />
      <Area area="blocks" />
      <Area area="after" />
    </div>
  );
}

/** The wheel over a left column that has nothing to scroll moves the right. */
function passWheel(e: WheelEvent<HTMLElement>) {
  const left = e.currentTarget;
  if (left.scrollHeight > left.clientHeight) return;
  left.nextElementSibling?.scrollBy({ top: e.deltaY });
}

/** The left column: the day, or the days of a longer range. */
function LeftColumn(props: {
  today: DayKey | null;
  onOpenDay: (day: DayKey) => void;
  onShowGuide: (() => void) | null;
  selected: number | null;
  onSelect: (start_ms: number) => void;
}) {
  const { kind } = useDashboardView();
  const day = kind === "day";
  return (
    <aside
      className="ledger-rail"
      aria-label={day ? "Your day" : "Days"}
      onWheel={passWheel}
    >
      <div className="rail-head">
        <h2>{day ? "Your day" : "Days"}</h2>
        {props.onShowGuide && (
          <button type="button" className="control" onClick={props.onShowGuide}>
            How to read this
          </button>
        )}
      </div>
      {day ? (
        <DayRail selected={props.selected} onSelect={props.onSelect} />
      ) : (
        <DaysRail today={props.today} onOpenDay={props.onOpenDay} />
      )}
    </aside>
  );
}

/**
 * The day stands still on the left, the numbers scroll on the right. A note
 * of the rail opens what its stretch held, on top of them.
 */
export function Ledger(props: {
  calm: boolean;
  guide: ReactNode;
  now: ReactNode;
  today: DayKey | null;
  onOpenDay: (day: DayKey) => void;
  onShowGuide: (() => void) | null;
}) {
  const { day } = useDashboardView();
  // The chosen stretch belongs to the day it was chosen on.
  const [chosen, setChosen] = useState<{ day: DayKey; start: number } | null>(
    null,
  );
  const selected = chosen && chosen.day === day ? chosen.start : null;
  const select = (start: number) => {
    setChosen(day && start !== selected ? { day, start } : null);
  };
  return (
    <div className="dash ledger" data-calm={props.calm || undefined}>
      <LeftColumn
        today={props.today}
        onOpenDay={props.onOpenDay}
        onShowGuide={props.onShowGuide}
        selected={selected}
        onSelect={select}
      />
      <div className="ledger-body">
        {props.guide}
        {selected !== null && (
          <StretchCard
            start={selected}
            onClose={() => {
              setChosen(null);
            }}
          />
        )}
        <Area area="summary" />
        {props.now}
        <Area area="blocks" order={LEDGER_BLOCKS} />
        <Area area="after" />
      </div>
    </div>
  );
}
