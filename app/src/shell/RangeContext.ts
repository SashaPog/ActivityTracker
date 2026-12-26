import { createContext } from "react";
import type { HeaderRange } from "./header";
import type { RangeActions } from "./RangePicker";

/** The range the dashboard shows, for the screens that follow it. */
export interface ShownRange extends RangeActions {
  range: HeaderRange;
}

/** `null` until today is known. */
export const RangeContext = createContext<ShownRange | null>(null);
