import type { UsedPart } from "./summary";

/** A stacked bar of used-time parts in state colors; empty parts take no room. */
export function StateBar({
  parts,
  thin = false,
}: {
  parts: readonly UsedPart[];
  thin?: boolean;
}) {
  return (
    <div
      className={thin ? "state-bar thin" : "state-bar"}
      role="img"
      aria-label={parts.map((p) => `${p.label} ${String(p.pct)}%`).join(", ")}
    >
      {parts
        .filter((p) => p.ms > 0)
        .map((p) => (
          <span
            key={p.className}
            className={`seg ${p.className}`}
            style={{ flexGrow: p.ms }}
          />
        ))}
    </div>
  );
}
