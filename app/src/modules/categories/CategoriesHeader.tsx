import { use } from "react";
import { categoriesUndo } from "../../api";
import { useSave } from "../../settings/pageState";
import { DayPick } from "../../shell/DayPick";
import { headerText } from "../../shell/header";
import { RangeContext } from "../../shell/RangeContext";
import { RangePicker } from "../../shell/RangePicker";

export type Part = "overview" | "tree" | "rules" | "uncategorized";

const PARTS: [Part, string][] = [
  ["overview", "Overview"],
  ["tree", "Tree"],
  ["rules", "Rules"],
  ["uncategorized", "Uncategorized"],
];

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
    <header className="topbar">
      <div className="topbar-title">
        <h1>Categories</h1>
        {range && (
          <div className="topbar-sub">
            <DayPick
              range={range.range}
              onDay={range.onDay}
              label={headerText(range.range).title}
            />
          </div>
        )}
        {error && <p className="error">{error}</p>}
      </div>
      <div className="topbar-controls">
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
        <div className="segmented" role="group" aria-label="Part">
          {PARTS.map(([key, label]) => (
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
    </header>
  );
}
