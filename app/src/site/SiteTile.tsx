import type { Tile } from "./badge";
import "./site.css";

/** A lock (Private time) and a browser window (Browser pages). */
function TileIcon({ kind }: { kind: "private" | "browser" }) {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2.2"
      aria-hidden="true"
    >
      {kind === "private" ? (
        <>
          <rect x="5" y="11" width="14" height="10" rx="2" />
          <path d="M8 11V8a4 4 0 0 1 8 0v3" />
        </>
      ) : (
        <>
          <rect x="3" y="4" width="18" height="16" rx="2" />
          <path d="M3 9h18M7 6.5h.01M10 6.5h.01" />
        </>
      )}
    </svg>
  );
}

/**
 * A site / app badge (task 4.6.2): sites in their domain's color with a
 * white initial, icons for Private time and Browser pages, a grey initial
 * for apps. `small` is the overlay size.
 */
export function SiteTile({ tile, small }: { tile: Tile; small?: boolean }) {
  const cls = `site-tile ${tile.kind}${small ? " small" : ""}`;
  switch (tile.kind) {
    case "site":
      return (
        <span
          className={cls}
          style={{ background: `var(--site-${String(tile.color)})` }}
          aria-hidden="true"
        >
          {tile.letter}
        </span>
      );
    case "letter":
      return (
        <span className={cls} aria-hidden="true">
          {tile.letter}
        </span>
      );
    case "private":
    case "browser":
      return (
        <span className={cls} aria-hidden="true">
          <TileIcon kind={tile.kind} />
        </span>
      );
  }
}
