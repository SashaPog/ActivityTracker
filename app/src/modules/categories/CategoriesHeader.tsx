import { use } from "react";
import type { CategoriesPage } from "../../api";
import { DayPick } from "../../shell/DayPick";
import { headerText, pickRange } from "../../shell/header";
import { RangeContext } from "../../shell/RangeContext";
import { RangePicker } from "../../shell/RangePicker";
import { UndoButton } from "./UndoButton";

export type Part =
  "overview" | "productivity" | "tree" | "rules" | "uncategorized";

/** The parts that only look, and follow the dashboard's range. */
const looking = (part: Part) => part === "overview" || part === "productivity";

const EDIT_PARTS: [Part, string][] = [
  ["tree", "Tree"],
  ["rules", "Rules"],
  ["uncategorized", "Uncategorized"],
];

type TabsProps = { part: Part; onPart: (part: Part) => void };

/** Which part of "Edit" is shown. */
function EditTabs({ part, onPart }: TabsProps) {
  if (looking(part)) return null;
  return (
    <div className="cats-subtabs">
      <div className="segmented" role="group" aria-label="Edit">
        {EDIT_PARTS.map(([key, label]) => (
          <button
            key={key}
            type="button"
            aria-pressed={key === part}
            onClick={() => {
              onPart(key);
            }}
          >
            {label}
          </button>
        ))}
      </div>
    </div>
  );
}

/** "Overview", "Productivity" or "Edit". */
function Tabs({ part, onPart }: TabsProps) {
  const editing = !looking(part);
  const tabs: [boolean, string, Part][] = [
    [part === "overview", "Overview", "overview"],
    [part === "productivity", "Productivity", "productivity"],
    [editing, "Edit categories and rules", "tree"],
  ];
  return (
    <div className="cats-tabs">
      <div className="cats-tab-row" role="group" aria-label="Part">
        {tabs.map(([chosen, label, to]) => (
          <button
            key={label}
            type="button"
            aria-pressed={chosen}
            onClick={() => {
              if (!chosen) onPart(to);
            }}
          >
            {label}
          </button>
        ))}
      </div>
    </div>
  );
}

export function CategoriesHeader(props: {
  part: Part;
  onPart: (part: Part) => void;
  page: CategoriesPage;
  onUndone: () => void;
}) {
  const { part, onPart, page, onUndone } = props;
  const shown = use(RangeContext);
  const range = looking(part) ? shown : null;
  return (
    <>
      <header className="topbar">
        <div className="topbar-title">
          <h1>Categories</h1>
          {range && (
            <div className="topbar-sub">
              <DayPick
                range={range.range}
                onPick={pickRange(range)}
                label={headerText(range.range).sub}
              />
            </div>
          )}
          {!range && (
            <div className="topbar-sub">
              A category is a folder for your time; a rule decides what goes
              into it.
            </div>
          )}
        </div>
        <div
          className={
            range ? "topbar-controls" : "topbar-controls cats-controls"
          }
        >
          {range && <RangePicker {...range} />}
          <UndoButton page={page} onUndone={onUndone} />
        </div>
      </header>
      <Tabs part={part} onPart={onPart} />
      <EditTabs part={part} onPart={onPart} />
    </>
  );
}
