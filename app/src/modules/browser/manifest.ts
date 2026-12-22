import type { Manifest } from "../../shell/manifest";
import { BrowserBlock } from "./BrowserBlock";
import { BrowserExtensionCard } from "./ExtensionCard";

/** The Browser module: its block on the dashboard and the extension's card. */
export const browser: Manifest = {
  module: "browser",
  cards: [
    {
      id: "browser",
      area: "blocks",
      order: 10,
      Card: BrowserBlock,
      hasData: (s) =>
        s.blocks.browser.used_ms > 0 || (s.sites?.entries.length ?? 0) > 0,
    },
  ],
  settingsCards: [
    {
      id: "browser-extension",
      page: "tracking",
      order: 10,
      Card: BrowserExtensionCard,
    },
  ],
};
