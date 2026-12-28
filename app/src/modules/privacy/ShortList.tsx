import { useState, type ReactNode } from "react";
import { holds } from "../../shell/lists";
import { SearchBox } from "../../shell/ListTools";
import { MoreList } from "../../shell/MoreList";

/** How many of a list stand on the page; the rest are in a window. */
export const FIRST = 5;

type Props<T> = {
  items: T[];
  /** What the search looks in. */
  words: (item: T) => string[];
  title: string;
  children: (items: T[]) => ReactNode;
};

function Searched<T>({ items, words, children }: Omit<Props<T>, "title">) {
  const [text, setText] = useState("");
  return (
    <>
      <div className="list-tools">
        <SearchBox
          label="Search the list"
          placeholder="Search by name"
          value={text}
          onChange={setText}
        />
      </div>
      {children(items.filter((i) => holds(text, ...words(i))))}
    </>
  );
}

/** The first of a list; all of it, with a search, opens in a window. */
export function ShortList<T>({ title, ...list }: Props<T>) {
  const count = list.items.length;
  return (
    <>
      {list.children(list.items.slice(0, FIRST))}
      {count > FIRST && (
        <MoreList label={`All ${String(count)}: search`} title={title}>
          <Searched {...list} />
        </MoreList>
      )}
    </>
  );
}
