import { useState, type ReactNode } from "react";
import { Dialog } from "./Dialog";

/**
 * "+ N more" under a list: the whole list opens in a window of its own, with
 * its own scroll, so the page does not grow.
 */
export function MoreList(props: {
  label: string;
  title: string;
  children: ReactNode;
}) {
  const { label, title, children } = props;
  const [open, setOpen] = useState(false);
  const close = () => {
    setOpen(false);
  };
  return (
    <>
      <button
        type="button"
        className="show-more"
        aria-haspopup="dialog"
        onClick={() => {
          setOpen(true);
        }}
      >
        {label}
      </button>
      {open && (
        <Dialog title={title} onClose={close} wide>
          <div className="dialog-list">{children}</div>
          <div className="dialog-actions">
            <button type="button" className="control" onClick={close}>
              Close
            </button>
          </div>
        </Dialog>
      )}
    </>
  );
}
