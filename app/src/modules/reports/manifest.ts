import { icons } from "../../shell/icons";
import type { Manifest } from "../../shell/manifest";
import { ReportsScreen } from "./ReportsScreen";

/** The weekly report (SPEC §9.4). */
export const reports: Manifest = {
  module: "reports",
  nav: [
    {
      screen: "reports",
      label: "Reports",
      icon: icons.reports,
      order: 30,
      ready: true,
      Page: ReportsScreen,
    },
  ],
};
