import { Dialog, DialogActions } from "../../shell/Dialog";

/** A question before something is removed. */
export function Confirm(props: {
  title: string;
  text: string;
  action: string;
  onYes: () => void;
  onClose: () => void;
}) {
  const { title, text, action, onYes, onClose } = props;
  return (
    <Dialog title={title} onClose={onClose}>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          onYes();
        }}
      >
        <p className="settings-note">{text}</p>
        <DialogActions action={action} onClose={onClose} careful />
      </form>
    </Dialog>
  );
}
