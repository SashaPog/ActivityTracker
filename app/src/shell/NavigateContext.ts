import { createContext } from "react";
import type { Screen } from "./manifest";

/** Opens another screen, for a card's link ("Open timeline"). */
export const NavigateContext = createContext<(screen: Screen) => void>(
  () => undefined,
);
