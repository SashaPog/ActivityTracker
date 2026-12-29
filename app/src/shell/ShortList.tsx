import type { ReactNode } from "react";
import { holds } from "./lists";
import { MoreList } from "./MoreList";
import { Searched } from "./Searched";

/** How many of a list stand on the page; the rest are in a window. */
export const FIRST = 5;

type Props<T> = {
  items: T[];
  /** What the search looks in. */
  words: (item: T) => string[];
  title: string;
  children: (items: T[]) => ReactNode;
};

/** The first of a list; all of it, with a search, opens in a window. */
export function ShortList<T>({ title, ...list }: Props<T>) {
  const count = list.items.length;
  return (
    <>
      {list.children(list.items.slice(0, FIRST))}
      {count > FIRST && (
        <MoreList label={`All ${String(count)}: search`} title={title}>
          <Searched>
            {(text) =>
              list.children(
                list.items.filter((i) => holds(text, ...list.words(i))),
              )
            }
          </Searched>
        </MoreList>
      )}
    </>
  );
}
