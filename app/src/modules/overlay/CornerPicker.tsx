import type { Corner, OverlayPosition } from "../../api";

const CORNERS: { corner: Corner; label: string }[] = [
  { corner: "top_left", label: "Top left" },
  { corner: "top_right", label: "Top right" },
  { corner: "bottom_left", label: "Bottom left" },
  { corner: "bottom_right", label: "Bottom right" },
];

/** Four buttons, one per screen corner; none pressed for a place set by hand. */
export function CornerPicker({
  position,
  onPick,
  label,
}: {
  position: OverlayPosition;
  onPick: (c: Corner) => void;
  label: string;
}) {
  const current = position.type === "corner" ? position.corner : null;
  return (
    <div className="segmented" role="group" aria-label={label}>
      {CORNERS.map((c) => (
        <button
          key={c.corner}
          type="button"
          aria-pressed={current === c.corner}
          onClick={() => {
            onPick(c.corner);
          }}
        >
          {c.label}
        </button>
      ))}
    </div>
  );
}
