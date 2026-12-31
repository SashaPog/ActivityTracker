import type { ReactNode } from "react";
import "./empty.css";

/** In place of a section's data: that there is none, and what brings it. */
export function Empty({ title, hint }: { title: string; hint?: string }) {
  return (
    <div className="empty">
      <b>{title}</b>
      {hint !== undefined && <span>{hint}</span>}
    </div>
  );
}

/** A whole screen with nothing to show: why, and what to do about it. */
export function EmptyScreen(props: {
  icon: ReactNode;
  title: string;
  hint: string;
  children?: ReactNode;
}) {
  return (
    <section className="empty-screen" aria-label={props.title}>
      <span className="empty-icon">{props.icon}</span>
      <h2>{props.title}</h2>
      <p>{props.hint}</p>
      {props.children}
    </section>
  );
}
