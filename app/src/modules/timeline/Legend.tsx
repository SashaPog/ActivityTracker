import type { Category, TimelinePiece } from "../../api";
import { STRIP_STATES } from "../../dashboard/strip";
import type { ColorBy } from "./pieces";

/** What the colors of the strips mean; "No data" is the hatch. */
export function Legend({
  by,
  categories,
  pieces,
}: {
  by: ColorBy;
  categories: Category[];
  pieces: TimelinePiece[];
}) {
  const used = new Set(pieces.map((p) => p.category));
  const items =
    by === "state"
      ? STRIP_STATES.map((s) => [s.label, `var(--state-${s.state})`])
      : categories.filter((c) => used.has(c.id)).map((c) => [c.name, c.color]);
  return (
    <ul className="tl-legend">
      {items.map(([label, color]) => (
        <li key={label}>
          <span className="tl-dot" style={{ background: color }} />
          {label}
        </li>
      ))}
      <li>
        <span className="tl-dot no-data" />
        No data
      </li>
    </ul>
  );
}
