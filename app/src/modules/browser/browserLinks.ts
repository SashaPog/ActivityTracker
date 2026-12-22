import type { BrowserLink } from "../../api";
import { formatDuration } from "../../format";

/** A browser row in Settings → Tracking (task 4.7). */
export interface LinkRow {
  id: string;
  name: string;
  state: BrowserLink["state"];
  stateLabel: string;
  detail: string;
}

const LABELS: Record<BrowserLink["state"], string> = {
  connected: "Connected",
  no_messages: "No messages",
  not_connected: "Not connected",
};

/**
 * The connected browsers whose extension is not of the app's version (task
 * 5.9): after an update the browser runs the old copy until it is reloaded.
 */
export function outdatedExtensions(
  links: readonly BrowserLink[],
  appVersion: string,
): string[] {
  return links
    .filter((l) => l.ext_version !== null && l.ext_version !== appVersion)
    .map((l) => l.name);
}

/** What follows the state in a detail line: version, profiles, Incognito. */
function extras(l: BrowserLink): string {
  const version = l.ext_version ? ` · v${l.ext_version}` : "";
  const profiles = l.profiles > 1 ? ` · ${l.profiles} profiles` : "";
  // Task 4.12: "Allow in Incognito" when known.
  const incognito =
    l.incognito_allowed === null
      ? ""
      : ` · Allow in Incognito ${l.incognito_allowed ? "on" : "off"}`;
  return `${version}${profiles}${incognito}`;
}

/** `ago` is how long since the last message, `null` if there was none. */
function detailOf(l: BrowserLink, ago: string | null): string {
  switch (l.state) {
    case "connected":
      return `last message ${ago === null ? "just now" : `${ago} ago`}${extras(l)}`;
    case "no_messages":
      return `connected, no messages${ago === null ? "" : ` for ${ago}`}${extras(l)}`;
    case "not_connected":
      return l.host_registered ? "host registered" : "host not registered";
  }
}

/** Rows for `links` at `nowMs`: the state and a detail line. */
export function linkRows(
  links: readonly BrowserLink[],
  nowMs: number,
): LinkRow[] {
  return links.map((l) => ({
    id: l.id,
    name: l.name,
    state: l.state,
    stateLabel: LABELS[l.state],
    detail: detailOf(
      l,
      l.last_message_ms === null
        ? null
        : formatDuration(Math.max(0, nowMs - l.last_message_ms)),
    ),
  }));
}
