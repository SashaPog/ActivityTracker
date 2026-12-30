import type { TimelinePiece } from "../api";
import { letterTile, siteTile, type Tile } from "../site/badge";
import { SiteTile } from "../site/SiteTile";
import { pieceName, pieceState, pieceTitle, stateLabel } from "./text";

function tileOf(p: TimelinePiece): Tile | null {
  if (p.kind === "nobody") return null;
  if (p.kind === "private") return { kind: "private" };
  return p.kind === "site" ? siteTile(p.name) : letterTile(p.name);
}

/** Who a stretch was: its badge, name and title. */
export function PieceHead({ piece }: { piece: TimelinePiece }) {
  const tile = tileOf(piece);
  const title = pieceTitle(piece);
  return (
    <div className="piece-head">
      {tile && <SiteTile tile={tile} />}
      <div className="piece-who">
        <strong>{pieceName(piece)}</strong>
        {title && <span>{title}</span>}
      </div>
    </div>
  );
}

/** The state of a stretch, in its color. */
export function PieceState({ piece }: { piece: TimelinePiece }) {
  return (
    <span className="piece-state" data-state={pieceState(piece)}>
      {stateLabel(piece)}
    </span>
  );
}
