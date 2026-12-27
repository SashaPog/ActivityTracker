import type { Corner, OverlayPosition } from "../../api";

const CORNERS: { corner: Corner; label: string }[] = [
  { corner: "top_left", label: "Top left" },
  { corner: "top_right", label: "Top right" },
  { corner: "bottom_left", label: "Bottom left" },
  { corner: "bottom_right", label: "Bottom right" },
];

/** The screen corner, or that the place was set by hand. */
export function CornerPicker({
  position,
  onPick,
  label,
}: {
  position: OverlayPosition;
  onPick: (c: Corner) => void;
  label: string;
}) {
  const current = position.type === "corner" ? position.corner : "custom";
  return (
    <select
      className="control"
      aria-label={label}
      value={current}
      onChange={(e) => {
        const picked = CORNERS.find((c) => c.corner === e.target.value);
        if (picked) onPick(picked.corner);
      }}
    >
      {current === "custom" && <option value="custom">Placed by hand</option>}
      {CORNERS.map((c) => (
        <option key={c.corner} value={c.corner}>
          {c.label}
        </option>
      ))}
    </select>
  );
}
