import { BlockCard } from "../../dashboard/BlockCard";
import { FocusCard } from "../../dashboard/FocusCard";
import { HeatmapCard } from "../../dashboard/HeatmapCard";
import { SummaryCard } from "../../dashboard/SummaryCard";
import { SwitchesCard } from "../../dashboard/SwitchesCard";
import { TimelineCard } from "../../dashboard/TimelineCard";
import { AboutPage } from "../../settings/AboutPage";
import { PassivePage } from "../../settings/counts/CountsPage";
import { DashboardPage } from "../../settings/DashboardPage";
import { DataPage } from "../../settings/DataPage";
import { GeneralPage } from "../../settings/GeneralPage";
import { ModulesPage } from "../../settings/ModulesPage";
import { InputCard } from "../../settings/InputCard";
import { PassiveCard } from "../../settings/PassiveCard";
import { icons } from "../../shell/icons";
import type { Manifest } from "../../shell/manifest";

function Games() {
  return <BlockCard block="games" title="Games" icon={icons.games} games />;
}

function Apps() {
  return <BlockCard block="apps" title="Apps" icon={icons.apps} />;
}

/** What is always there: the core (window, input, privacy) and its screens. */
export const core: Manifest = {
  nav: [
    {
      screen: "dashboard",
      label: "Dashboard",
      icon: icons.dashboard,
      order: 10,
      ready: true,
    },
    {
      screen: "settings",
      label: "Settings",
      icon: icons.settings,
      order: 60,
      ready: true,
    },
  ],
  settingsPages: [
    {
      id: "general",
      label: "General",
      order: 10,
      Page: GeneralPage,
      words: "design look classic ledger",
    },
    {
      id: "dashboard",
      label: "Dashboard",
      order: 15,
      Page: DashboardPage,
      words:
        "blocks order hide show move timeline categories focus switching background",
    },
    {
      id: "tracking",
      label: "Tracking",
      order: 30,
      words: "browser extension install chrome edge brave idle",
    },
    {
      id: "passive",
      label: "Passive",
      order: 32,
      Page: PassivePage,
      rows: false,
      words:
        "rules seen lately apps and games block list allow list kind threshold sound video fullscreen microphone",
    },
    {
      id: "modules",
      label: "Modules",
      order: 40,
      Page: ModulesPage,
      show: (switches) => switches > 0,
    },
    {
      id: "data",
      label: "Data",
      order: 50,
      Page: DataPage,
      words: "backup file size",
    },
    {
      id: "about",
      label: "About",
      order: 60,
      Page: AboutPage,
      rows: false,
      words: "version license",
    },
  ],
  settingsCards: [
    { id: "passive", page: "tracking", order: 5, Card: PassiveCard },
    { id: "input", page: "tracking", order: 40, Card: InputCard },
  ],
  cards: [
    {
      id: "summary",
      title: "Time at the PC",
      area: "summary",
      order: 10,
      Card: SummaryCard,
    },
    { id: "games", title: "Games", area: "blocks", order: 20, Card: Games },
    { id: "apps", title: "Apps", area: "blocks", order: 30, Card: Apps },
    {
      id: "timeline",
      title: "Day timeline",
      area: "timeline",
      order: 10,
      Card: TimelineCard,
    },
    {
      id: "focus",
      title: "Focus sessions",
      area: "detail",
      order: 20,
      Card: FocusCard,
    },
    {
      id: "switches",
      title: "Switching between apps",
      area: "detail",
      order: 30,
      Card: SwitchesCard,
    },
    {
      id: "heatmap",
      title: "When you use the PC",
      area: "detail",
      order: 40,
      Card: HeatmapCard,
    },
  ],
};
