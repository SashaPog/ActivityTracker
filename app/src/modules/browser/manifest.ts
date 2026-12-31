import type { Manifest } from "../../shell/manifest";
import { BrowserBlock } from "./BrowserBlock";
import { BrowserExtensionCard } from "./ExtensionCard";

/** The Browser module: its block on the dashboard and the extension's card. */
export const browser: Manifest = {
  module: "browser",
  cards: [
    {
      id: "browser",
      title: "Browser",
      area: "blocks",
      order: 10,
      Card: BrowserBlock,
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
