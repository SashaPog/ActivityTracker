import { useState } from "react";
import type { TimelinePiece } from "../../api";
import { formatDuration } from "../../format";
import { nameOf, parts, stretches, type Grouping, type NameOf } from "./groups";
import { StretchRows } from "./StretchRows";

const GROUPINGS: [Grouping, string][] = [
  ["category", "Category"],
  ["app", "App and site"],
  ["window", "Every window"],
];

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
  const grouping = picked === "category" && !category ? "app" : picked;
  const name = nameOf(grouping, category ?? (() => ""));
  return (
    <>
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
      {parts(stretches(pieces, name), dayStart).map((part) => (
        <section key={part.name} className="card settings-card">
          <h2>
            {part.name} · {formatDuration(part.ms)}
          </h2>
          <StretchRows
            stretches={part.stretches}
            color={color}
            onPick={onPick}
            tall
          />
        </section>
      ))}
    </>
  );
}
