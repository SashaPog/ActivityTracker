import type { ComponentType, ReactNode } from "react";
import type { Live } from "../api";
import type { NowRow, ShownStats } from "../dashboard/live";
import type { StatsQuery } from "../dashboard/useDashboardStats";

/** The left nav's screens (SPEC §9.1). */
export type Screen =
  "dashboard" | "timeline" | "reports" | "categories" | "privacy" | "settings";

export interface NavEntry {
  screen: Screen;
  label: string;
  icon: ReactNode;
  order: number;
  /** `false`: shown greyed out, "coming in a later phase". */
  ready: boolean;
}

/** A Settings page; without `Page` it is made of the cards that name it. */
export interface SettingsPageEntry {
  id: string;
  label: string;
  order: number;
  Page?: ComponentType;
  /** Left out of the list while this says no (given how many switches there are). */
  show?: (switchCount: number) => boolean;
}

/** A card on a Settings page that is made of cards. */
export interface SettingsCardEntry {
  id: string;
  page: string;
  order: number;
  Card: ComponentType;
}

/** What the dashboard hands every card. */
export interface CardContext {
  stats: ShownStats;
  live: Live | null;
  /** The range is the current day: "Used today", and a row in front. */
  isToday: boolean;
  /** The row in front (Today only). */
  now: NowRow | null;
  /** Show seconds (dashboard setting), else minutes. */
  seconds: boolean;
  /** Detailed: the query its full lists follow. */
  detailed: StatsQuery | null;
}

/** Where a dashboard card goes; the dashboard knows the areas, not the cards. */
export type DashboardArea = "summary" | "blocks" | "timeline" | "after";

export interface DashboardCardEntry {
  id: string;
  area: DashboardArea;
  order: number;
  Card: ComponentType<{ ctx: CardContext }>;
  /**
   * Whether the range holds data of this card. A card of a module that is
   * off stays while it does, so old time does not vanish.
   */
  hasData?: (stats: ShownStats) => boolean;
}

/** What one UI module adds to the app (TARGET-ARCHITECTURE §4). */
export interface Manifest {
  /** The key of the Rust module (`ModuleInfo.key`); none: always on. */
  module?: string;
  nav?: NavEntry[];
  settingsPages?: SettingsPageEntry[];
  settingsCards?: SettingsCardEntry[];
  cards?: DashboardCardEntry[];
}
