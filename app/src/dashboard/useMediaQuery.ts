import { useSyncExternalStore } from "react";

/** The query's list, where the environment has media queries. */
function listOf(query: string): MediaQueryList | null {
  return typeof window.matchMedia === "function"
    ? window.matchMedia(query)
    : null;
}

/** Whether a media query holds now; `false` where there are none. */
export function useMediaQuery(query: string): boolean {
  return useSyncExternalStore(
    (changed) => {
      const list = listOf(query);
      list?.addEventListener("change", changed);
      return () => {
        list?.removeEventListener("change", changed);
      };
    },
    () => listOf(query)?.matches ?? false,
  );
}
