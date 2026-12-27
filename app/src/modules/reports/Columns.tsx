import type { ReactNode } from "react";

export interface Column {
  label: string;
  /** Said above the column. */
  value: string;
  /** Height, % of the tallest. */
  height: number;
  /** What fills the column, from the bottom up. */
  parts?: ReactNode;
}

/** A week as upright columns, one a day. */
export function Columns(props: { name: string; columns: Column[] }) {
  return (
    <ul className="report-columns" aria-label={props.name}>
      {props.columns.map((c) => (
        <li key={c.label} title={`${c.label}: ${c.value}`}>
          <span>{c.value}</span>
          <span className="report-column">
            <span
              className={c.parts ? "report-stack" : "report-fill"}
              style={{ height: `${String(c.height)}%` }}
            >
              {c.parts}
            </span>
          </span>
          <span>{c.label}</span>
        </li>
      ))}
    </ul>
  );
}
