import "../../settings/settings.css";
import "./categories.css";
import type { TimelinePiece } from "../../api";
import { RuleDialog } from "./RuleDialog";
import { NEW_RULE } from "./rules";
import { useCategories } from "./useCategories";

/** The rule dialog, filled in from a piece of the timeline. */
export function PieceRule(props: {
  piece: TimelinePiece;
  onClose: () => void;
}) {
  const { piece, onClose } = props;
  const { page } = useCategories();
  if (page === null) return null;
  const start = {
    ...NEW_RULE,
    match_type: piece.kind === "site" ? ("domain" as const) : ("app" as const),
    pattern: piece.value,
    category: piece.category,
  };
  return (
    <RuleDialog start={start} page={page} onDone={onClose} onClose={onClose} />
  );
}
