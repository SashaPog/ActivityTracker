import type { TimelinePiece } from "../../api";
import { localTime } from "../../dashboard/strip";
import { formatDuration } from "../../format";
import type { Stretch } from "./groups";

/** Rows of a list of the day; in the Day book longer ones are taller. */
export function StretchRows(props: {
  stretches: Stretch[];
  color: (piece: TimelinePiece) => string;
  onPick: (piece: TimelinePiece) => void;
  tall?: boolean;
}) {
  const { stretches, color, onPick, tall } = props;
  return (
    <ol className="tl-list">
      {stretches.map((s) => (
        <li key={s.start_ms}>
          <button
            type="button"
            className="control tl-row"
            // One step of height for each quarter of an hour, at most six.
            data-tall={
              tall ? Math.min(6, Math.floor(s.ms / 900_000)) : undefined
            }
            onClick={() => {
              onPick(s.piece);
            }}
          >
            <span className="cats-time">{localTime(s.start_ms)}</span>
            <i className="tl-dot" style={{ background: color(s.piece) }} />
            <span className="tl-name">{s.name}</span>
            <b>{formatDuration(s.ms)}</b>
          </button>
        </li>
      ))}
    </ol>
  );
}
