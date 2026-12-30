import { useEffect, useEffectEvent, useState, type ReactNode } from "react";
import { toApiError } from "../api";

/** How long the text must stay the same: a search reads all history. */
const SETTLE_MS = 250;

/** What `search` finds for `text`; an answer to an older text is dropped. */
function useFound<T>(search: (text: string) => Promise<T[]>, text: string) {
  const [found, setFound] = useState<T[]>([]);
  const [error, setError] = useState<string | null>(null);
  const ask = useEffectEvent(() => search(text));
  useEffect(() => {
    if (text === "") return;
    let cancelled = false;
    const id = setTimeout(() => {
      ask().then(
        (hits) => {
          if (cancelled) return;
          setFound(hits);
          setError(null);
        },
        (e: unknown) => {
          if (!cancelled) setError(toApiError(e).message);
        },
      );
    }, SETTLE_MS);
    return () => {
      cancelled = true;
      clearTimeout(id);
    };
  }, [text]);
  return { found, setFound, error };
}

/** A search in the recorded history; `children` lists what it found. */
export function HistoryBox<T>(props: {
  search: (text: string) => Promise<T[]>;
  children: (found: T[], clear: () => void) => ReactNode;
}) {
  const { search, children } = props;
  const [text, setText] = useState("");
  const { found, setFound, error } = useFound(search, text);
  return (
    <div className="settings-field">
      <input
        type="search"
        className="control"
        placeholder="Find in your history"
        aria-label="Find in your history"
        onChange={(e) => {
          setText(e.target.value);
          if (e.target.value === "") setFound([]);
        }}
      />
      {children(found, () => {
        setFound([]);
      })}
      {error && <p className="error">{error}</p>}
    </div>
  );
}
