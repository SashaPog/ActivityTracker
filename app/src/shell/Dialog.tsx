import { useEffect, useRef, type MouseEvent, type ReactNode } from "react";
import "./dialog.css";

/** Whether a click on the dialog landed on the dimmed page around it. */
function outside(e: MouseEvent<HTMLDialogElement>): boolean {
  if (e.target !== e.currentTarget) return false;
  const r = e.currentTarget.getBoundingClientRect();
  const across = e.clientX < r.left || e.clientX > r.right;
  return across || e.clientY < r.top || e.clientY > r.bottom;
}

/**
 * A modal box: focus stays in it; Escape or a click outside closes it. A
 * click must begin and end outside, so a selection dragged out does not.
 */
export function Dialog(props: {
  title: string;
  onClose: () => void;
  children: ReactNode;
  /** For a list: wider, and the list scrolls inside it. */
  wide?: boolean;
}) {
  const { title, onClose, children, wide = false } = props;
  const ref = useRef<HTMLDialogElement>(null);
  const pressedOutside = useRef(false);
  useEffect(() => {
    const box = ref.current;
    if (box === null) return;
    // jsdom has no modal dialogs.
    if (typeof box.showModal === "function") box.showModal();
    else box.setAttribute("open", "");
    // A list's search box is not ringed before anyone asks for it.
    if (wide) box.focus();
  }, [wide]);
  return (
    <dialog
      ref={ref}
      className={wide ? "dialog wide" : "dialog"}
      aria-label={title}
      tabIndex={wide ? -1 : undefined}
      onMouseDown={(e) => {
        pressedOutside.current = outside(e);
      }}
      onClick={(e) => {
        if (pressedOutside.current && outside(e)) onClose();
      }}
      onCancel={(e) => {
        e.preventDefault();
        onClose();
      }}
    >
      <h2>{title}</h2>
      {children}
    </dialog>
  );
}

/** The row under a dialog's form: Cancel, and the button that submits it. */
export function DialogActions(props: {
  action: string;
  onClose: () => void;
  /** Cancel has the focus: the action removes something. */
  careful?: boolean;
}) {
  const { action, onClose, careful } = props;
  return (
    <div className="dialog-actions">
      <button
        type="button"
        className="control"
        onClick={onClose}
        autoFocus={careful}
      >
        Cancel
      </button>
      <button type="submit" className="control primary">
        {action}
      </button>
    </div>
  );
}
