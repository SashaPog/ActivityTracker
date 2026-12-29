import type { Category, TimelinePiece } from "../../api";
import { STRIP_STATES } from "../../dashboard/strip";
import { categoryLegend, type ColorBy } from "./pieces";

/** The states, and what played behind if the day has any. */
function stateLegend(pieces: TimelinePiece[]): [string, string][] {
  const states = STRIP_STATES.map((s): [string, string] => [
    s.label,
    `var(--state-${s.state})`,
  ]);
  return pieces.some((p) => p.layer !== "main")
    ? [...states, ["Background", "var(--state-background)"]]
    : states;
}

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
  const items =
    by === "state" ? stateLegend(pieces) : categoryLegend(pieces, categories);
  return (
    <ul className="tl-legend">
      {items.map(([label, color]) => (
        <li key={label}>
          <span className="tl-dot" style={{ background: color }} />
          {label}
        </li>
      ))}
      {by === "category" && (
        <>
          <li>
            <span className="tl-dot tl-sw-passive" />
            Passive: lighter
          </li>
          <li>
            <span className="tl-dot tl-sw-afk" />
            AFK: hatched
          </li>
        </>
      )}
      <li>
        <span className="tl-dot no-data" />
        No data
      </li>
    </ul>
  );
}
