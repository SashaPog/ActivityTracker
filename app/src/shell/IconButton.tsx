import type { ReactNode } from "react";
import "./table.css";

/** A button that is only its icon; `label` says what it does. */
export function IconButton(props: {
  label: string;
  icon: ReactNode;
  onClick: () => void;
}) {
  const { label, icon, onClick } = props;
  return (
    <button
      type="button"
      className="icon-button"
      aria-label={label}
      title={label}
      onClick={onClick}
    >
      {icon}
    </button>
  );
}
