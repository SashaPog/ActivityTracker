import { use } from "react";
import { categoriesUndo } from "../../api";
import { useSave } from "../../settings/pageState";
import { DayPick } from "../../shell/DayPick";
import { headerText, pickRange } from "../../shell/header";
import { RangeContext } from "../../shell/RangeContext";
import { RangePicker } from "../../shell/RangePicker";

export type Part = "overview" | "tree" | "rules" | "uncategorized";

const EDIT_PARTS: [Part, string][] = [
  ["tree", "Tree"],
  ["rules", "Rules"],
  ["uncategorized", "Uncategorized"],
];

type TabsProps = { part: Part; onPart: (part: Part) => void };

/** Which part of "Edit" is shown. */
function EditTabs({ part, onPart }: TabsProps) {
  if (part === "overview") return null;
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

/** "Overview" or "Edit". */
function Tabs({ part, onPart }: TabsProps) {
  const editing = part !== "overview";
  const tabs: [boolean, string, Part][] = [
    [!editing, "Overview", "overview"],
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
  /** Whether there is a change to take back. */
  canUndo: boolean;
  onUndone: () => void;
}) {
  const { part, onPart, canUndo, onUndone } = props;
  const { error, save } = useSave();
  const shown = use(RangeContext);
  // Only the overview follows the dashboard's range.
  const range = part === "overview" ? shown : null;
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
          {error && <p className="error">{error}</p>}
        </div>
        <div
          className={
            range ? "topbar-controls" : "topbar-controls cats-controls"
          }
        >
          {range && <RangePicker {...range} />}
          {canUndo && (
            <button
              type="button"
              className="control"
              onClick={() => {
                save(categoriesUndo(), onUndone);
              }}
            >
              Undo last change
            </button>
          )}
        </div>
      </header>
      <Tabs part={part} onPart={onPart} />
      <EditTabs part={part} onPart={onPart} />
    </>
  );
}
