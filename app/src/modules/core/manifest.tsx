import { BlockCard } from "../../dashboard/BlockCard";
import { SummaryCard } from "../../dashboard/SummaryCard";
import { TimelineCard } from "../../dashboard/TimelineCard";
import { AboutPage } from "../../settings/AboutPage";
import { AppRulesCard } from "../../settings/AppRulesCard";
import { DataPage } from "../../settings/DataPage";
import { GeneralPage } from "../../settings/GeneralPage";
import { ModulesPage } from "../../settings/ModulesPage";
import { PassiveCard } from "../../settings/PassiveCard";
import { icons } from "../../shell/icons";
import type { CardContext, Manifest } from "../../shell/manifest";

function Summary({ ctx }: { ctx: CardContext }) {
  return (
    <SummaryCard
      summary={ctx.stats.summary}
      label={ctx.isToday ? "Used today" : "Used"}
      seconds={ctx.seconds}
    />
  );
}

function Games({ ctx }: { ctx: CardContext }) {
  return (
    <BlockCard
      ctx={ctx}
      block="games"
      title="Games"
      icon={icons.games}
      totals={ctx.stats.blocks.games}
      games
    />
  );
}

function Apps({ ctx }: { ctx: CardContext }) {
  return (
    <BlockCard
      ctx={ctx}
      block="apps"
      title="Apps"
      icon={icons.apps}
      totals={ctx.stats.blocks.apps}
    />
  );
}

function Timeline({ ctx }: { ctx: CardContext }) {
  return <TimelineCard days={ctx.stats.strips} />;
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
      screen: "timeline",
      label: "Timeline",
      icon: icons.timeline,
      order: 20,
      ready: false,
    },
    {
      screen: "reports",
      label: "Reports",
      icon: icons.reports,
      order: 30,
      ready: false,
    },
    {
      screen: "categories",
      label: "Categories",
      icon: icons.categories,
      order: 40,
      ready: false,
    },
    {
      screen: "privacy",
      label: "Privacy",
      icon: icons.privacy,
      order: 50,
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
    { id: "summary", area: "summary", order: 10, Card: Summary },
    { id: "games", area: "blocks", order: 20, Card: Games },
    { id: "apps", area: "blocks", order: 30, Card: Apps },
    { id: "timeline", area: "timeline", order: 10, Card: Timeline },
  ],
};
