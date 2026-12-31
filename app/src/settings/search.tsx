import { createContext, useContext, type ReactNode } from "react";

/** What is typed in the search of Settings; empty: every row shows. */
export const SearchContext = createContext("");

const escape = (word: string) => word.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** What finds the words of `query`, each where a word begins. */
const finders = (query: string) =>
  query
    .trim()
    .split(/\s+/)
    .filter(Boolean)
    .map((word) => `(?<![\\p{L}\\p{N}])${escape(word)}`);

/** Whether `text` holds every word of `query`, in any order. */
export const isFound = (text: string, query: string): boolean =>
  finders(query).every((f) => new RegExp(f, "iu").test(text));

/** Whether a row with these texts is to be shown. */
export function useFound(...texts: ReactNode[]): boolean {
  const query = useContext(SearchContext);
  return isFound(texts.filter((t) => typeof t === "string").join(" "), query);
}

/** `text` with the searched words marked. */
export function Marked({ text }: { text: ReactNode }) {
  const found = finders(useContext(SearchContext));
  if (typeof text !== "string" || found.length === 0) return text;
  // A group keeps the found words in the split: they are the odd parts.
  const parts = text.split(new RegExp(`(${found.join("|")})`, "giu"));
  return parts.map((part, i) =>
    i % 2 === 1 ? <mark key={i}>{part}</mark> : part,
  );
}
