import type { ReactNode } from "react";
import { Dialog, DialogActions } from "../../shell/Dialog";

/** A question before something is removed. */
export function Confirm(props: {
  title: string;
  text: string;
  action: string;
  onYes: () => void;
  onClose: () => void;
  /** A choice beside the question. */
  children?: ReactNode;
}) {
  const { title, text, action, onYes, onClose, children } = props;
  return (
    <Dialog title={title} onClose={onClose}>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          onYes();
        }}
      >
        <p className="settings-note">{text}</p>
        {children}
        <DialogActions action={action} onClose={onClose} careful />
      </form>
    </Dialog>
  );
}
