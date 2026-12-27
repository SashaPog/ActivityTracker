import type { ReactNode } from "react";
import "./table.css";

/** A word in a small frame, with a dot of its color if it has one. */
export function Tag(props: {
  children: ReactNode;
  color?: string;
  tone?: string;
}) {
  const { children, color, tone } = props;
  return (
    <span className="tag" data-tone={tone}>
      {color !== undefined && <i style={{ background: color }} />}
      {children}
    </span>
  );
}
