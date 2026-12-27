/**
 * Site badges (task 4.6.2): a site's color is picked from its domain, so
 * it is the same everywhere (Browser block, Detailed lite, popup, overlay).
 * The popup has its own copy in `browser-extension/popupModel.js` (a test keeps
 * them equal).
 */

/** How many `--site-N` colors `tokens.css` has. */
export const SITE_COLORS = 10;

/**
 * The domain's color, 1..{@link SITE_COLORS} (`var(--site-N)`): 32-bit
 * FNV-1a over its UTF-16 code units.
 */
export function siteColor(domain: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < domain.length; i++) {
    h ^= domain.charCodeAt(i);
    h = Math.imul(h, 0x01000193) >>> 0;
  }
  return (h % SITE_COLORS) + 1;
}

/** What a badge tile shows. */
export type Tile =
  | { kind: "site"; letter: string; color: number }
  | { kind: "private" }
  | { kind: "browser" }
  | { kind: "letter"; letter: string; color: number };

/** The tile for a site domain; `(browser)` is "Browser pages". */
export function siteTile(domain: string): Tile {
  if (domain === "(browser)") return { kind: "browser" };
  return {
    kind: "site",
    letter: domain.charAt(0).toUpperCase(),
    color: siteColor(domain),
  };
}

/** The tile of an app or alias: its initial, colored by its name. */
export function letterTile(
  name: string,
  letter = name.charAt(0).toUpperCase(),
): Tile {
  return { kind: "letter", letter, color: siteColor(name) };
}
