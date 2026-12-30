import { useState } from "react";
import type { TimelinePiece } from "../api";

/** The clicked piece of `day`; one of another day is not shown. */
export function useChosen(day: string | null) {
  const [chosen, setChosen] = useState<{
    day: string | null;
    piece: TimelinePiece;
  } | null>(null);
  return {
    chosen: day !== null && chosen?.day === day ? chosen.piece : null,
    choose: (piece: TimelinePiece) => {
      setChosen({ day, piece });
    },
    close: () => {
      setChosen(null);
    },
  };
}
