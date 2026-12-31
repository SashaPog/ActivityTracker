import type { ComponentType, ReactNode } from "react";
import type { TimelinePiece } from "../api";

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
  /** The screen itself; the dashboard and Settings are the shell's own. */
  Page?: ComponentType;
}

/** A Settings page; without `Page` it is made of the cards that name it. */
export interface SettingsPageEntry {
  id: string;
  label: string;
  order: number;
  Page?: ComponentType;
  /** What the search also finds the page by, besides its rows. */
  words?: string;
  /** `false`: the page has no rows to search, only lists or texts. */
  rows?: boolean;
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

/** Where a dashboard card goes; the dashboard knows the areas, not the cards. */
export type DashboardArea =
  "summary" | "categories" | "blocks" | "detail" | "timeline" | "after";

export interface DashboardCardEntry {
  id: string;
  /** What the settings call it. */
  title: string;
  area: DashboardArea;
  order: number;
  /**
   * The card asks for its own data. `off` says its module is off: it is
   * there only while the range still holds its time, so old time stays.
   */
  Card: ComponentType<{ off: boolean }>;
}

/** What can be done with a piece of the timeline (SPEC §9.3). */
export interface PieceAction {
  id: string;
  label: string;
  order: number;
  /** The dialog the button opens. */
  Dialog: ComponentType<{ piece: TimelinePiece; onClose: () => void }>;
}

/** What one UI module adds to the app (ARCHITECTURE §8). */
export interface Manifest {
  /** The key of the Rust module (`ModuleInfo.key`); none: always on. */
  module?: string;
  nav?: NavEntry[];
  settingsPages?: SettingsPageEntry[];
  settingsCards?: SettingsCardEntry[];
  cards?: DashboardCardEntry[];
  pieceActions?: PieceAction[];
}
