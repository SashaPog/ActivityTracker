import { use, useEffect, useState } from "react";
import "../../settings/settings.css";
import "./timeline.css";
import type { CategoriesPage, TimelinePiece } from "../../api";
import { MANIFESTS } from "../../modules";
import { LiveProvider } from "../../dashboard/useLive";
import { DayPick } from "../../shell/DayPick";
import { headerText, pickRange } from "../../shell/header";
import { RangeContext, type ShownRange } from "../../shell/RangeContext";
import { RangePicker } from "../../shell/RangePicker";
import { Panel } from "../../strip/Panel";
import { useChosen } from "../../strip/useChosen";
import { TimelineViews, type View } from "./TimelineViews";
import { BoneBox } from "../../shell/Loading";
import { useLayout } from "./useLayout";
import { useTimeline } from "./useTimeline";

const VIEWS: [View, string][] = [
  ["book", "Day book"],
  ["strips", "Strips"],
  ["list", "As a list"],
];

function Header({ shown }: { shown: ShownRange }) {
  const { title, sub } = headerText(shown.range);
  return (
    <header className="topbar">
      <div className="topbar-title">
        <h1>Timeline · {title}</h1>
        <div className="topbar-sub">
          <DayPick
            range={shown.range}
            onPick={pickRange(shown)}
            label={sub}
            daysOnly
          />
        </div>
      </div>
      <div className="topbar-controls">
        <RangePicker {...shown} daysOnly />
      </div>
    </header>
  );
}

function ViewSwitch(props: {
  views: [View, string][];
  view: View;
  onView: (view: View) => void;
}) {
  const { views, view, onView } = props;
  return (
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
  );
}

/** What the chosen bar was, or how to choose one. */
function Chosen(props: {
  piece: TimelinePiece | null;
  categories: CategoriesPage | null;
  onClose: () => void;
  onDone: () => void;
}) {
  const { piece, ...rest } = props;
  if (piece) return <Panel piece={piece} all={MANIFESTS} {...rest} />;
  return (
    <section className="card tl-panel">
      <h2>Click a bar</h2>
      <p className="settings-note">
        The panel shows what it was and lets you make a category rule or hide
        it. A rule changes every day the same way.
      </p>
    </section>
  );
}

function Day({ shown, ledger }: { shown: ShownRange; ledger: boolean }) {
  const [view, setView] = useState<View>(ledger ? "book" : "strips");
  const [changes, setChanges] = useState(0);
  const { day } = shown.range;
  const { timeline, categories, error } = useTimeline(day, changes);
  const { chosen, choose, close } = useChosen(day, timeline?.pieces ?? []);
  return (
    <>
      <Header shown={shown} />
      {error && <p className="error">{error}</p>}
      <div className="tl-layout">
        <div className="tl-main">
          {!timeline && !error && (
            <div className="loading-screen" aria-busy="true">
              <BoneBox height={36} />
              <BoneBox height={320} />
            </div>
          )}
          {timeline && (
            <TimelineViews
              view={view}
              timeline={timeline}
              categories={categories}
              onPick={choose}
              lead={
                <ViewSwitch
                  views={VIEWS.filter(([v]) => v !== "book" || ledger)}
                  view={view}
                  onView={setView}
                />
              }
            />
          )}
        </div>
        {timeline && timeline.pieces.length > 0 && (
          <Chosen
            piece={chosen}
            categories={categories}
            onClose={close}
            onDone={() => {
              close();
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
  return (
    <LiveProvider>
      <Day shown={shown} ledger={layout === "ledger"} />
    </LiveProvider>
  );
}
