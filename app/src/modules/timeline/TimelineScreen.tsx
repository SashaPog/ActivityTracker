import { use, useEffect, useState } from "react";
import "../../settings/settings.css";
import "./timeline.css";
import type { TimelinePiece } from "../../api";
import { MANIFESTS } from "../../modules";
import { DayPick } from "../../shell/DayPick";
import { headerText } from "../../shell/header";
import { RangeContext, type ShownRange } from "../../shell/RangeContext";
import { RangePicker } from "../../shell/RangePicker";
import { Panel } from "./Panel";
import { TimelineViews, type View } from "./TimelineViews";
import { useLayout } from "./useLayout";
import { useTimeline } from "./useTimeline";

const VIEWS: [View, string][] = [
  ["book", "Day book"],
  ["strips", "Strips"],
  ["list", "As a list"],
];

function Header(props: {
  shown: ShownRange;
  views: [View, string][];
  view: View;
  onView: (view: View) => void;
}) {
  const { shown, views, view, onView } = props;
  return (
    <header className="topbar">
      <div className="topbar-title">
        <h1>Timeline · {headerText(shown.range).title}</h1>
        <div className="topbar-sub">
          <DayPick
            range={shown.range}
            onDay={shown.onDay}
            label={headerText(shown.range).sub}
          />
        </div>
      </div>
      <div className="topbar-controls">
        <RangePicker {...shown} daysOnly />
        <div className="segmented" role="group" aria-label="View">
          {views.map(([v, label]) => (
            <button
              key={v}
              type="button"
              aria-pressed={v === view}
              onClick={() => {
                onView(v);
              }}
            >
              {label}
            </button>
          ))}
        </div>
      </div>
    </header>
  );
}

function Day({ shown, ledger }: { shown: ShownRange; ledger: boolean }) {
  const [view, setView] = useState<View>(ledger ? "book" : "strips");
  const [piece, setPiece] = useState<TimelinePiece | null>(null);
  const [changes, setChanges] = useState(0);
  const { day } = shown.range;
  const { timeline, categories, error } = useTimeline(day, changes);
  return (
    <>
      <Header
        shown={shown}
        views={VIEWS.filter(([v]) => v !== "book" || ledger)}
        view={view}
        onView={setView}
      />
      {error && <p className="error">{error}</p>}
      <div className="tl-layout">
        <div className="tl-main">
          {timeline && (
            <TimelineViews
              view={view}
              timeline={timeline}
              categories={categories}
              onPick={setPiece}
            />
          )}
        </div>
        {piece && (
          <Panel
            piece={piece}
            categories={categories}
            all={MANIFESTS}
            onClose={() => {
              setPiece(null);
            }}
            onDone={() => {
              setPiece(null);
              setChanges((n) => n + 1);
            }}
          />
        )}
      </div>
    </>
  );
}

/** What happened when, on one day (SPEC §9.3). */
export function TimelineScreen() {
  const shown = use(RangeContext);
  const layout = useLayout();
  const kind = shown?.range.kind;
  const onKind = shown?.onKind;
  // The timeline is of one day: a week or month of the dashboard becomes one.
  useEffect(() => {
    if (kind !== undefined && kind !== "day") onKind?.("day");
  }, [kind, onKind]);
  if (shown?.range.kind !== "day" || layout === null) return null;
  return <Day shown={shown} ledger={layout === "ledger"} />;
}
