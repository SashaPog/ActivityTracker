import type { Manifest } from "../../shell/manifest";
import { BackgroundCard } from "./BackgroundCard";

/** The Background layers: what played beside the window in front (task 5.7). */
export const background: Manifest = {
  module: "background",
  cards: [
    {
      id: "background",
      area: "after",
      order: 10,
      Card: BackgroundCard,
      hasData: ({ background: b }) =>
        b !== undefined && b.watch_ms + b.audio_ms > 0,
    },
  ],
};
