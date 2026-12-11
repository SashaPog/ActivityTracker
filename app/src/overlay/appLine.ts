import type { AppLine, NowLabel } from "../api";
import { formatDuration, nowLabelText } from "../format";

/**
 * A piece of an overlay text line (task 4.7.1). When a line is too wide,
 * `name` parts (the app) shrink first, then `site` parts; `fixed` parts
 * (times, separators) never shrink, so nothing important is cut.
 */
export interface TextPart {
  text: string;
  fit: "name" | "site" | "fixed";
}

/** The header: "Google Chrome · youtube.com", or the name alone. */
export function whoParts(label: NowLabel, site: string | null): TextPart[] {
  const name: TextPart = { text: nowLabelText(label), fit: "name" };
  return site
    ? [name, { text: " · ", fit: "fixed" }, { text: site, fit: "site" }]
    : [name];
}

/**
 * The "app today" line (task 3.12.1): "<app> · today 2 h · AFK 5 min";
 * games "<game> · played … · AFK …"; browsers add the site line
 * "youtube.com · today 46 min". With a site, the app name is left out when
 * the header above already shows it (`headerShowsName`), as it would only
 * repeat it (task 4.7.1).
 */
export function appLineParts(
  l: AppLine,
  headerShowsName: boolean,
): { main: TextPart[]; site: TextPart[] | null } {
  const time: TextPart = {
    text: `${l.game ? "played" : "today"} ${formatDuration(l.used_ms)} · AFK ${formatDuration(l.afk_ms)}`,
    fit: "fixed",
  };
  const main: TextPart[] =
    l.site && headerShowsName
      ? [
          {
            ...time,
            text: time.text.charAt(0).toUpperCase() + time.text.slice(1),
          },
        ]
      : [
          { text: nowLabelText(l.label), fit: "name" },
          { text: " · ", fit: "fixed" },
          time,
        ];
  return {
    main,
    site: l.site
      ? [
          { text: l.site.domain, fit: "site" },
          {
            text: ` · today ${formatDuration(l.site.today_ms)}`,
            fit: "fixed",
          },
        ]
      : null,
  };
}

/** The parts as one string (tests, tooltips). */
export function partsText(parts: TextPart[]): string {
  return parts.map((p) => p.text).join("");
}
