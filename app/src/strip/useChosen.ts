import { useState } from "react";
import type { TimelinePiece } from "../api";
import { asOfNow, goesOn, wholeStretches } from "./stretches";

interface Chosen {
  day: string | null;
  piece: TimelinePiece;
  /** It was not over when it was clicked. */
  open: boolean;
}

/** A piece that goes on, with the end it has among `pieces` now. */
function grown({ piece, open }: Chosen, pieces: TimelinePiece[]) {
  if (!open) return piece;
  const layer = pieces.filter((p) => p.layer === piece.layer);
  return asOfNow(wholeStretches(layer), piece);
}

/**
 * The clicked piece of `day`, one of `pieces`; one of another day is not
 * shown. A piece that is not over grows with the time.
 */
export function useChosen(day: string | null, pieces: TimelinePiece[]) {
  const [chosen, setChosen] = useState<Chosen | null>(null);
  const mine = day !== null && chosen?.day === day ? chosen : null;
  return {
    chosen: mine && grown(mine, pieces),
    choose: (piece: TimelinePiece) => {
      setChosen({ day, piece, open: goesOn(piece, pieces) });
    },
    close: () => {
      setChosen(null);
    },
  };
}
