import type { AppLine } from "../api";
import { formatDuration, nowLabelText } from "../format";

/**
 * The "app today" line (task 3.12.1): "<app> · today 2 h · AFK 5 min";
 * games "<game> · played … · AFK …"; browsers add "youtube.com · today 46 min".
 */
export function appLineText(l: AppLine): { main: string; site: string | null } {
  const name = nowLabelText(l.label);
  const time = `${l.game ? "played" : "today"} ${formatDuration(l.used_ms)}`;
  return {
    main: `${name} · ${time} · AFK ${formatDuration(l.afk_ms)}`,
    site: l.site
      ? `${l.site.domain} · today ${formatDuration(l.site.today_ms)}`
      : null,
  };
}
