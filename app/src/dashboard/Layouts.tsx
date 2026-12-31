import { useState, type ReactNode, type WheelEvent } from "react";
import type { DayKey } from "../api";
import { MANIFESTS } from "../modules";
import type { DashboardArea } from "../shell/manifest";
import { useModules } from "../shell/ModulesContext";
import { dashboardCards } from "../shell/modules";
import { arranged, sectionsOf } from "./arrange";
import { useArrangement, useDashboardView } from "./DashboardView";
import { DayRail } from "./DayRail";
import { DaysRail } from "./DaysRail";
import { StretchCard } from "./StretchCard";

/** The shown cards of one area, in the user's order. */
function Area({
  area,
  ledger = false,
}: {
  area: DashboardArea;
  ledger?: boolean;
}) {
  const { modules } = useModules();
  const { detailed } = useDashboardView();
  const { hidden, order } = useArrangement();
  const cards = arranged(
    dashboardCards(MANIFESTS, modules, area),
    order,
    ledger && area === "blocks" ? area : undefined,
  ).filter((c) => !hidden.includes(c.id));
  if (cards.length === 0) return null;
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

/** The parts below the summary, in the user's order. */
function Sections({ ledger = false }: { ledger?: boolean }) {
  const { order } = useArrangement();
  return arranged(sectionsOf(ledger), order).map(({ id }) =>
    id === "detail" ? (
      <DetailArea key={id} />
    ) : (
      <Area key={id} area={id} ledger={ledger} />
    ),
  );
}

/** The cards that only Detailed has. */
function DetailArea() {
  const { detailed } = useDashboardView();
  return detailed ? (
    <div className="dash-detail">
      <Area area="detail" />
    </div>
  ) : null;
}

/** One flow: now, the summary, the day strip, the blocks, the background. */
export function Classic({ calm, now }: { calm: boolean; now: ReactNode }) {
  return (
    <div className="dash classic" data-calm={calm || undefined}>
      {now}
      <div className="dash-top">
        <Area area="summary" />
        <Area area="categories" />
      </div>
      <Sections />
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
      <h2>{day ? "Your day" : "Days"}</h2>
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
  now: ReactNode;
  today: DayKey | null;
  onOpenDay: (day: DayKey) => void;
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
        selected={selected}
        onSelect={select}
      />
      <div className="ledger-body">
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
        <Sections ledger />
      </div>
    </div>
  );
}
