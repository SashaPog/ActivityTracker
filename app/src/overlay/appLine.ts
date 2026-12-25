import type { AppLine, NowLabel } from "../api";
import { formatDuration, nowLabelText } from "../format";

/**
 * A piece of an overlay text line (task 4.7.1). When a line is too wide,
 * `name` parts (the app) shrink first, then `site` parts; `fixed` parts
 * (labels, times, separators) never shrink, so nothing important is cut.
 */
export interface TextPart {
  text: string;
  fit: "name" | "site" | "fixed";
}

/** Vendor prefixes left out of app names in the overlay (task 4.7.2). */
const VENDORS = ["Google ", "Microsoft ", "Mozilla ", "Adobe ", "Apple "];

/**
 * A short display name for the overlay: "Google Chrome" → "Chrome",
 * "Microsoft Edge" → "Edge". Other names stay as they are (the name part
 * of a line still shrinks with "…" if it is too long).
 */
export function shortAppName(name: string): string {
  const v = VENDORS.find((p) => name.startsWith(p) && name.length > p.length);
  return v ? name.slice(v.length) : name;
}

/** The label's name; apps get their short name. */
function labelName(label: NowLabel): string {
  return label.type === "app" ? shortAppName(label.name) : nowLabelText(label);
}

const dur = (ms: number, seconds: boolean) => formatDuration(ms, { seconds });

/**
 * The header: "Chrome · youtube.com", or the name alone. With `siteOnly`
 * (the pill, task 4.10.2) a shown site replaces the browser's name, so the
 * site is never cut for it.
 */
export function whoParts(
  label: NowLabel,
  site: string | null,
  siteOnly = false,
): TextPart[] {
  const name: TextPart = { text: labelName(label), fit: "name" };
  if (!site) return [name];
  const s: TextPart = { text: site, fit: "site" };
  return siteOnly ? [s] : [name, { text: " · ", fit: "fixed" }, s];
}

/**
 * The app-today line (tasks 3.12.1, 4.7.2): "Chrome · 8 min · AFK 0 s";
 * games "Aion 2 · played 2 h 5 min · AFK 3 min"; browsers add the site
 * line "youtube.com · 7 min". The label says whose time it is, so no
 * line reads like another.
 */
export function appLineParts(
  l: AppLine,
  seconds: boolean,
): { main: TextPart[]; site: TextPart[] | null } {
  const used = `${l.game ? "played " : ""}${dur(l.used_ms, seconds)}`;
  return {
    main: [
      { text: labelName(l.label), fit: "name" },
      { text: ` · ${used} · AFK ${dur(l.afk_ms, seconds)}`, fit: "fixed" },
    ],
    site: l.site
      ? [
          { text: l.site.domain, fit: "site" },
          { text: ` · ${dur(l.site.today_ms, seconds)}`, fit: "fixed" },
        ]
      : null,
  };
}

/**
 * Today's used time over all apps (task 4.7.2; named as on the dashboard
 * since 4.10.2): "At the PC today · 32 min · AFK 0 s"; without `afkMs`, "At the
 * PC today · 32 min".
 */
export function totalParts(
  usedMs: number | null,
  afkMs: number | null,
  seconds: boolean,
): TextPart[] {
  const parts = ["At the PC today"];
  if (usedMs !== null) parts.push(dur(usedMs, seconds));
  if (afkMs !== null) parts.push(`AFK ${dur(afkMs, seconds)}`);
  return [{ text: parts.join(" · "), fit: "fixed" }];
}

/** The parts as one string (tests, tooltips). */
export function partsText(parts: TextPart[]): string {
  return parts.map((p) => p.text).join("");
}
