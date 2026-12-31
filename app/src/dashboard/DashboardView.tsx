import { createContext, useContext, type ReactNode } from "react";
import type { DayKey } from "../api";
import type { RangeKind } from "../range";
import { BoneRows } from "../shell/Loading";
import { useCardStats, type CardQuery, type CardRange } from "./useCardStats";

import type { StateOnly } from "./stateFilter";
import { AS_MADE, type Arrangement } from "./useDashboardSettings";

/** What every card of the dashboard shares: the range and how to show it. */
export interface DashboardViewState {
  kind: RangeKind;
  /** `null` until the current day is known. */
  day: DayKey | null;
  /** The range is the current day: "At the PC today", and a row in front. */
  isToday: boolean;
  /** The range holds today. A past one is not asked again and again. */
  isCurrent: boolean;
  /** Show seconds (dashboard setting), else minutes. */
  seconds: boolean;
  /** Detailed: the blocks come with their full lists. */
  detailed: boolean;
  /** Detailed: the blocks show only the time in this state (task 7.5). */
  only?: StateOnly | null;
  /** What the user arranged; without it, all as made. */
  own?: Arrangement;
}

const DashboardViewContext = createContext<DashboardViewState>({
  kind: "day",
  day: null,
  isToday: false,
  isCurrent: true,
  seconds: true,
  detailed: false,
});

export function DashboardViewProvider(props: {
  value: DashboardViewState;
  children: ReactNode;
}) {
  return (
    <DashboardViewContext value={props.value}>
      {props.children}
    </DashboardViewContext>
  );
}

export function useDashboardView(): DashboardViewState {
  return useContext(DashboardViewContext);
}

/** What the user arranged in Settings → Dashboard. */
export const useArrangement = () => useDashboardView().own ?? AS_MADE;

/** A card's own query over the dashboard's range. */
export function useCard<Stored, Shown>(
  query: CardQuery<Stored, Shown>,
  options: Pick<CardRange, "extra" | "enabled"> = {},
) {
  const { kind, day } = useDashboardView();
  return useCardStats(query, { kind, day, ...options });
}

/** In place of a list: plates while it is asked for, or why it failed. */
export function ListLoading(props: { error: string | null; rows: number }) {
  if (props.error) return <CardError error={props.error} />;
  return <BoneRows rows={props.rows} />;
}

/** The line a card shows when its query failed and it has nothing else. */
export function CardError({ error }: { error: string | null }) {
  return error ? <p className="error">{error}</p> : null;
}
