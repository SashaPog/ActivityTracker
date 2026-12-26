import { BlockCard } from "../../dashboard/BlockCard";
import { FocusCard } from "../../dashboard/FocusCard";
import { GameSessionsCard } from "../../dashboard/GameSessionsCard";
import { HeatmapCard } from "../../dashboard/HeatmapCard";
import { SummaryCard } from "../../dashboard/SummaryCard";
import { SwitchesCard } from "../../dashboard/SwitchesCard";
import { TimelineCard } from "../../dashboard/TimelineCard";
import { AboutPage } from "../../settings/AboutPage";
import { AppRulesCard } from "../../settings/AppRulesCard";
import { DataPage } from "../../settings/DataPage";
import { GeneralPage } from "../../settings/GeneralPage";
import { ModulesPage } from "../../settings/ModulesPage";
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
      screen: "reports",
      label: "Reports",
      icon: icons.reports,
      order: 30,
      ready: false,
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
    { id: "general", label: "General", order: 10, Page: GeneralPage },
    { id: "tracking", label: "Tracking", order: 30 },
    {
      id: "modules",
      label: "Modules",
      order: 40,
      Page: ModulesPage,
      show: (switches) => switches > 0,
    },
    { id: "data", label: "Data", order: 50, Page: DataPage },
    { id: "about", label: "About", order: 60, Page: AboutPage },
  ],
  settingsCards: [
    { id: "passive", page: "tracking", order: 20, Card: PassiveCard },
    { id: "app-rules", page: "tracking", order: 30, Card: AppRulesCard },
  ],
  cards: [
    { id: "summary", area: "summary", order: 10, Card: SummaryCard },
    { id: "games", area: "blocks", order: 20, Card: Games },
    { id: "apps", area: "blocks", order: 30, Card: Apps },
    { id: "timeline", area: "timeline", order: 10, Card: TimelineCard },
    { id: "sessions", area: "detail", order: 10, Card: GameSessionsCard },
    { id: "focus", area: "detail", order: 20, Card: FocusCard },
    { id: "switches", area: "detail", order: 30, Card: SwitchesCard },
    { id: "heatmap", area: "detail", order: 40, Card: HeatmapCard },
  ],
};
