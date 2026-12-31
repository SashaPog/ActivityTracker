import { useEffect, useState } from "react";

/** How long the last range stays while the next one is asked for. */
const LATE_MS = 200;

/**
 * Whether the answer for `asked` takes so long that what is shown, which is
 * of something else, must go. `null`: nothing is waited for.
 */
export function useLate(asked: unknown): boolean {
  const [late, setLate] = useState<unknown>(null);
  useEffect(() => {
    if (asked === null) return;
    const id = setTimeout(() => {
      setLate(() => asked);
    }, LATE_MS);
    return () => {
      clearTimeout(id);
    };
  }, [asked]);
  return asked !== null && late === asked;
}
