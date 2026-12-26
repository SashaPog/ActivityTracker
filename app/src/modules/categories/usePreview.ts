import { useEffect, useState } from "react";
import {
  categoriesPreview,
  toApiError,
  type CategoryChange,
  type CategoryPreview,
} from "../../api";

/** How long the change must stay the same before it is asked about. */
const SETTLE_MS = 300;

interface Answer {
  /** The change it answers. */
  asked: string;
  preview: CategoryPreview | null;
  error: string | null;
}

const NONE: Answer = { asked: "", preview: null, error: null };

/** What `change` would move, asked again when it changes; none without one. */
export function usePreview(change: CategoryChange | null) {
  const [answer, setAnswer] = useState(NONE);
  const asked = change === null ? "" : JSON.stringify(change);
  useEffect(() => {
    if (asked === "") return;
    let cancelled = false;
    const give = (found: Omit<Answer, "asked">) => {
      if (!cancelled) setAnswer({ asked, ...found });
    };
    const id = setTimeout(() => {
      categoriesPreview(JSON.parse(asked) as CategoryChange).then(
        (preview) => {
          give({ preview, error: null });
        },
        (e: unknown) => {
          give({ preview: null, error: toApiError(e).message });
        },
      );
    }, SETTLE_MS);
    return () => {
      cancelled = true;
      clearTimeout(id);
    };
  }, [asked]);
  // An answer to an older change says nothing about this one.
  return answer.asked === asked ? answer : NONE;
}
