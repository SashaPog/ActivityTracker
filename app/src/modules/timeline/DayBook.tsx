import { useState } from "react";
import type { TimelinePiece } from "../../api";
import { formatDuration } from "../../format";
import { byTime, ordered, type Order } from "../../shell/order";
import { OrderChoice } from "../../shell/OrderChoice";
import {
  nameOf,
  parts,
  stretches,
  type Grouping,
  type NameOf,
  type Stretch,
} from "./groups";
import { StretchRows } from "./StretchRows";

const GROUPINGS: [Grouping, string][] = [
  ["category", "Category"],
  ["app", "App and site"],
  ["window", "Every window"],
];

type RowsProps = {
  color: (piece: TimelinePiece) => string;
  onPick: (piece: TimelinePiece) => void;
};

/** By time: the parts of the day; by length: one list. */
function Ordered(
  props: RowsProps & { found: Stretch[]; dayStart: number; order: Order },
) {
  const { found, dayStart, order, ...rows } = props;
  if (!byTime(order))
    return (
      <section className="card settings-card">
        <StretchRows stretches={ordered(found, order)} {...rows} tall />
      </section>
    );
  const inParts = parts(found, dayStart);
  if (order === "newest") inParts.reverse();
  return inParts.map((part) => (
    <section key={part.name} className="card settings-card">
      <h2>
        {part.name} · {formatDuration(part.ms)}
      </h2>
      <StretchRows stretches={ordered(part.stretches, order)} {...rows} tall />
    </section>
  ));
}

/** The day as a book: Morning, Afternoon and Evening (SPEC §9.3). */
export function DayBook(props: {
  pieces: TimelinePiece[];
  dayStart: number;
  /** The category of a piece; `null` while there are none. */
  category: NameOf | null;
  color: (piece: TimelinePiece) => string;
  onPick: (piece: TimelinePiece) => void;
}) {
  const { pieces, dayStart, category, color, onPick } = props;
  const [picked, setPicked] = useState<Grouping>("category");
  const [order, setOrder] = useState<Order>("newest");
  const grouping = picked === "category" && !category ? "app" : picked;
  const name = nameOf(grouping, category ?? (() => ""));
  return (
    <>
      <div className="list-filters">
        <div className="segmented" role="group" aria-label="Group by">
          {GROUPINGS.filter(([g]) => g !== "category" || category).map(
            ([g, label]) => (
              <button
                key={g}
                type="button"
                aria-pressed={g === grouping}
                onClick={() => {
                  setPicked(g);
                }}
              >
                {label}
              </button>
            ),
          )}
        </div>
        <OrderChoice order={order} onOrder={setOrder} />
      </div>
      <Ordered
        found={stretches(pieces, name)}
        dayStart={dayStart}
        order={order}
        color={color}
        onPick={onPick}
      />
    </>
  );
}
