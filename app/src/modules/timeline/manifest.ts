import { icons } from "../../shell/icons";
import type { Manifest } from "../../shell/manifest";
import { TimelineScreen } from "./TimelineScreen";

/** The timeline screen (SPEC §9.3). It is core: it has no switch. */
export const timeline: Manifest = {
  nav: [
    {
      screen: "timeline",
      label: "Timeline",
      icon: icons.timeline,
      order: 20,
      ready: true,
      Page: TimelineScreen,
    },
  ],
};
