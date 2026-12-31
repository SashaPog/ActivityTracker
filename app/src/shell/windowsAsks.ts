/** What Windows says to a media query; jsdom has no `matchMedia`. */
const asked = (query: string) =>
  typeof window.matchMedia === "function" ? window.matchMedia(query) : null;

/** Whether Windows asks for `query` now. */
export const windowsAsks = (query: string) => asked(query)?.matches === true;

/** Calls `refresh` when the answer changes; returns how to stop. */
export function onWindowsChange(query: string, refresh: () => void) {
  const answer = asked(query);
  answer?.addEventListener("change", refresh);
  return () => {
    answer?.removeEventListener("change", refresh);
  };
}
