import { useState, type ReactNode } from "react";
import { SearchBox } from "./ListTools";

/** A list in a window under its search; `children` gets what is typed. */
export function Searched({
  children,
}: {
  children: (text: string) => ReactNode;
}) {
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
      {children(text)}
    </>
  );
}
