import { useState, type ReactNode } from "react";
import type { CategoriesPage, Timeline, TimelinePiece } from "../../api";
import { DayBook } from "./DayBook";
import { nameOf, stretches } from "./groups";
import { colorOf, type ColorBy } from "./pieces";
import { StretchRows } from "./StretchRows";
import { Strips } from "./Strips";
import type { Span } from "../../strip/span";
import { pieceName } from "./text";
import { ZoomBar } from "./ZoomBar";

export type View = "book" | "strips" | "list";

interface ViewProps {
  timeline: Timeline;
  categories: CategoriesPage | null;
  onPick: (piece: TimelinePiece) => void;
  /** The choice of view, first in the tool row. */
  lead: ReactNode;
}

const COLOR_KEY = "ui.timeline_color";

/** "By category" or "By state", as it was chosen last. */
function useColorBy(): [ColorBy, (by: ColorBy) => void] {
  const [by, setBy] = useState<ColorBy>(() =>
    localStorage.getItem(COLOR_KEY) === "state" ? "state" : "category",
  );
  const choose = (next: ColorBy) => {
    localStorage.setItem(COLOR_KEY, next);
    setBy(next);
  };
  return [by, choose];
}

/** The strips with their zoom; the zoom is kept while the day is the same. */
function Zoomed({ timeline, categories, onPick, lead }: ViewProps) {
  const day = { lo: timeline.range.from_ms, hi: timeline.range.to_ms };
  const [span, setSpan] = useState<Span>(day);
  const [by, setBy] = useColorBy();
  const colorBy = categories ? by : "state";
  return (
    <>
      <ZoomBar
        lead={lead}
        span={span}
        day={day}
        pieces={timeline.pieces}
        onSpan={setSpan}
        by={colorBy}
        onBy={categories && setBy}
      />
      <section className="card settings-card">
        <Strips
          pieces={timeline.pieces}
          categories={categories?.categories ?? []}
          by={colorBy}
          span={span}
          day={day}
          onSpan={setSpan}
          onPick={onPick}
        />
      </section>
    </>
  );
}

export function TimelineViews(props: ViewProps & { view: View }) {
  const { view, timeline, categories, onPick, lead } = props;
  if (timeline.pieces.length === 0)
    return (
      <p className="settings-note tl-empty">
        Nothing on the timeline yet. Each minute you use the PC shows here.
      </p>
    );
  if (view === "strips")
    return <Zoomed key={timeline.range.from_ms} {...props} />;
  const tools = <div className="tl-tools">{lead}</div>;
  const color = (p: TimelinePiece) =>
    colorOf(p, categories ? "category" : "state", categories?.categories ?? []);
  const category = categories
    ? (p: TimelinePiece) =>
        categories.categories.find((c) => c.id === p.category)?.name ??
        (p.kind === "private" ? "Private time" : "Uncategorized")
    : null;
  if (view === "book")
    return (
      <>
        {tools}
        <DayBook
          pieces={timeline.pieces}
          dayStart={timeline.range.from_ms}
          category={category}
          color={color}
          onPick={onPick}
        />
      </>
    );
  return (
    <>
      {tools}
      <section className="card settings-card">
        <StretchRows
          stretches={stretches(timeline.pieces, nameOf("app", pieceName))}
          color={color}
          onPick={onPick}
        />
      </section>
    </>
  );
}
