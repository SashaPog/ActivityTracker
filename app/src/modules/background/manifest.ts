import { BackgroundPage } from "../../settings/counts/CountsPage";
import type { Manifest } from "../../shell/manifest";
import { BackgroundCard } from "./BackgroundCard";

/** The Background layers: what played beside the window in front (task 5.7). */
export const background: Manifest = {
  module: "background",
  settingsPages: [
    {
      id: "background",
      label: "Background",
      order: 34,
      Page: BackgroundPage,
      rows: false,
      words: "rules seen lately block list allow list music",
    },
  ],
  cards: [
    {
      id: "background",
      title: "In the background",
      area: "after",
      order: 10,
      Card: BackgroundCard,
    },
  ],
};
