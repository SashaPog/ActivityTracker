import { icons } from "../../shell/icons";
import type { Manifest } from "../../shell/manifest";
import { PrivacyScreen } from "./PrivacyScreen";

/** The privacy screen (SPEC §9.6). Privacy is core: it has no switch. */
export const privacy: Manifest = {
  nav: [
    {
      screen: "privacy",
      label: "Privacy",
      icon: icons.privacy,
      order: 50,
      ready: true,
      Page: PrivacyScreen,
    },
  ],
};
