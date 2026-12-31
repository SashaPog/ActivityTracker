import { useState } from "react";
import { categoriesUndo, type CategoriesPage } from "../../api";
import { localTime } from "../../clock";
import { useSave } from "../../settings/pageState";
import { Dialog, DialogActions } from "../../shell/Dialog";
import { undoLines } from "./rules";

const WHEN = new Intl.DateTimeFormat("en-US", {
  month: "short",
  day: "numeric",
});

/** "Undo last change": says what it takes back, and asks. */
export function UndoButton(props: {
  page: CategoriesPage;
  onUndone: () => void;
}) {
  const { page, onUndone } = props;
  const { error, save } = useSave();
  const [asking, setAsking] = useState(false);
  const { undo } = page;
  if (undo === null) return null;
  const close = () => {
    setAsking(false);
  };
  return (
    <>
      <button
        type="button"
        className="control"
        aria-haspopup="dialog"
        onClick={() => {
          setAsking(true);
        }}
      >
        Undo last change…
      </button>
      {error && <p className="error">{error}</p>}
      {asking && (
        <Dialog
          title={`Undo the change of ${WHEN.format(undo.made_ms)}, ${localTime(undo.made_ms)}?`}
          onClose={close}
        >
          <form
            onSubmit={(e) => {
              e.preventDefault();
              close();
              save(categoriesUndo(), onUndone);
            }}
          >
            <ul>
              {undoLines(page, undo).map((line) => (
                <li key={line}>{line}</li>
              ))}
            </ul>
            <DialogActions action="Undo" onClose={close} careful />
          </form>
        </Dialog>
      )}
    </>
  );
}
