import { useState } from "react";
import type { CategoriesPage, TimelinePiece } from "../api";
import type { PieceAction } from "../shell/manifest";
import { useModules } from "../shell/ModulesContext";
import { pieceActions } from "../shell/modules";
import { PieceHead, PieceState } from "./PieceHead";
import { pieceLength, pieceSpan } from "./text";
import "./marks.css";

/** The category and the level of a piece, in words. */
function categoryOf(page: CategoriesPage, piece: TimelinePiece) {
  if (piece.level === null) return null;
  const category = page.categories.find((c) => c.id === piece.category);
  const name =
    category?.name ??
    (piece.kind === "private" ? "Private time" : "Uncategorized");
  return `${name} · ${page.levels[piece.level] ?? ""}`;
}

/** The side panel of a chosen piece: what it was and what to do with it. */
export function Panel(props: {
  piece: TimelinePiece;
  categories: CategoriesPage | null;
  /** The manifests' actions come through here. */
  all: Parameters<typeof pieceActions>[0];
  onClose: () => void;
  onDone: () => void;
}) {
  const { piece, categories, all, onClose, onDone } = props;
  const { modules } = useModules();
  const [open, setOpen] = useState<PieceAction | null>(null);
  const named = piece.kind === "app" || piece.kind === "site";
  const category = categories && categoryOf(categories, piece);
  const facts = [
    ["Duration", pieceLength(piece)],
    ["Time", pieceSpan(piece)],
    ["State", <PieceState key="state" piece={piece} />],
    ["Category", category],
  ] as const;
  return (
    <aside className="tl-panel" aria-label="Chosen bar">
      <div className="piece-top">
        <PieceHead piece={piece} />
        <button type="button" className="control" onClick={onClose}>
          Close
        </button>
      </div>
      <dl className="piece-facts">
        {facts.map(
          ([label, value]) =>
            value && (
              <div key={label}>
                <dt>{label}</dt>
                <dd>{value}</dd>
              </div>
            ),
        )}
      </dl>
      {piece.url && <p className="piece-url">{piece.url}</p>}
      {named ? (
        <div className="piece-actions">
          {pieceActions(all, modules).map((action) => (
            <button
              key={action.id}
              type="button"
              className="control"
              onClick={() => {
                setOpen(action);
              }}
            >
              {action.label}
            </button>
          ))}
        </div>
      ) : (
        <p className="piece-url">
          Nothing is stored below this, so there is nothing to make a rule from.
        </p>
      )}
      {open && (
        <open.Dialog
          piece={piece}
          onClose={() => {
            setOpen(null);
            onDone();
          }}
        />
      )}
    </aside>
  );
}
