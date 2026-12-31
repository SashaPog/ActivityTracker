import type { Manifest } from "../../shell/manifest";
import { OverlayPage } from "./OverlayPage";

/**
 * The Overlay: its settings page. It keeps its own switch on that page
 * (`overlay.enabled`), so it is not on the Modules page.
 */
export const overlay: Manifest = {
  module: "overlay",
  settingsPages: [
    {
      id: "overlay",
      label: "Overlay",
      order: 20,
      Page: OverlayPage,
      words: "widgets corner pill card blocks session",
    },
  ],
};
