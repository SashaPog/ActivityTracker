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

/** Rows for `links` at `nowMs`: the state and a detail line. */
export function linkRows(
  links: readonly BrowserLink[],
  nowMs: number,
): LinkRow[] {
  return links.map((l) => {
    const ago =
      l.last_message_ms === null
        ? null
        : formatDuration(Math.max(0, nowMs - l.last_message_ms));
    // Task 4.12: several profiles, and "Allow in Incognito" when known.
    const profiles = l.profiles > 1 ? ` · ${l.profiles} profiles` : "";
    const incognito =
      l.incognito_allowed === null
        ? ""
        : ` · Allow in Incognito ${l.incognito_allowed ? "on" : "off"}`;
    const version = `${l.ext_version ? ` · v${l.ext_version}` : ""}${profiles}${incognito}`;
    let detail: string;
    switch (l.state) {
      case "connected":
        detail = `last message ${ago ?? "just now"}${ago ? " ago" : ""}${version}`;
        break;
      case "no_messages":
        detail = `connected, no messages${ago ? ` for ${ago}` : ""}${version}`;
        break;
      case "not_connected":
        detail = l.host_registered ? "host registered" : "host not registered";
        break;
    }
    return {
      id: l.id,
      name: l.name,
      state: l.state,
      stateLabel: LABELS[l.state],
      detail,
    };
  });
}
