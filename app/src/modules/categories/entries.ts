import { letterTile, siteTile, type Tile } from "../../site/badge";
import type { CategoryEntry, CategoryRuleDraft } from "../../api";

/** What a pick or a drop of an entry fills in. */
export type Picked = Pick<CategoryRuleDraft, "match_type" | "pattern">;

/** A site gets a rule for its domain, an app one for the app. */
export function ruleFor(entry: CategoryEntry): Picked {
  return {
    match_type: entry.kind === "site" ? "domain" : "app",
    pattern: entry.value,
  };
}

/** The type of the drag data of an app, a site or a page. */
export const DRAGGED_ENTRY = "application/x-entry";

/** The props that let an entry or a page be dragged onto a category. */
export function dragged(picked: Picked) {
  return {
    draggable: true,
    onDragStart: (e: { dataTransfer: DataTransfer }) => {
      e.dataTransfer.setData(DRAGGED_ENTRY, JSON.stringify(picked));
    },
  };
}

/** An entry's badge. */
export function tileOf(entry: CategoryEntry): Tile {
  if (entry.kind === "site") return siteTile(entry.name);
  if (entry.kind === "private") return { kind: "private" };
  return letterTile(entry.name);
}
