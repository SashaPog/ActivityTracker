import { useState } from "react";
import type { CategoriesPage, TimelinePiece } from "../api";
import type { PieceAction } from "../shell/manifest";
import { useModules } from "../shell/ModulesContext";
import { pieceActions } from "../shell/modules";
import { pieceName, pieceTime } from "./text";
import "../settings/settings.css";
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
  const facts = [
    ["Time", pieceTime(piece)],
    ["Title", piece.title],
    ["Address", piece.url],
    ["Category", categories && categoryOf(categories, piece)],
  ];
  return (
    <aside className="card settings-card tl-panel" aria-label="Chosen bar">
      <div className="settings-inline">
        <h2>{pieceName(piece)}</h2>
        <button type="button" className="control" onClick={onClose}>
          Close
        </button>
      </div>
      <dl>
        {facts.map(
          ([label, value]) =>
            value && (
              <div key={label}>
                <dt className="settings-hint">{label}</dt>
                <dd>{value}</dd>
              </div>
            ),
        )}
      </dl>
      {named ? (
        pieceActions(all, modules).map((action) => (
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
        ))
      ) : (
        <p className="settings-note">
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
