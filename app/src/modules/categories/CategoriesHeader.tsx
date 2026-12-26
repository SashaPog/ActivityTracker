import { categoriesUndo } from "../../api";
import { useSave } from "../../settings/pageState";

export type Part = "tree" | "rules" | "uncategorized";

const PARTS: [Part, string][] = [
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
  return (
    <header className="topbar">
      <div className="topbar-title">
        <h1>Categories</h1>
        {error && <p className="error">{error}</p>}
      </div>
      <div className="topbar-controls">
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
