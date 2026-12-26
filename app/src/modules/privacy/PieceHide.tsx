import "../../settings/settings.css";
import "./privacy.css";
import { privacyGet, type TimelinePiece } from "../../api";
import { usePage } from "../../settings/pageState";
import { RuleForm } from "./RuleForm";
import { NEW_RULE } from "./rules";

/** The privacy rule dialog, filled in from a piece of the timeline. */
export function PieceHide(props: {
  piece: TimelinePiece;
  onClose: () => void;
}) {
  const { piece, onClose } = props;
  const { value } = usePage(privacyGet);
  if (value === null) return null;
  const rule = {
    ...NEW_RULE,
    match_type: piece.kind === "site" ? ("domain" as const) : ("app" as const),
    pattern: piece.value,
  };
  return (
    <RuleForm
      editing={{ id: null, rule }}
      names={value.aliases.map((a) => a.name)}
      onSaved={onClose}
      onClose={onClose}
    />
  );
}
