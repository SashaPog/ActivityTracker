import { useState, type ReactNode } from "react";
import { holds } from "../../shell/lists";
import { SearchBox } from "../../shell/ListTools";
import { MoreList } from "../../shell/MoreList";

/** A row of a long table and the name a search finds it by. */
export interface Named {
  name: string;
  row: ReactNode;
}

function Table({ head, rows }: { head: string[]; rows: Named[] }) {
  return (
    <div className="cnt">
      <table className={head.length > 2 ? "cnt-table" : "cnt-table cnt-short"}>
        <thead>
          <tr>
            {head.map((h, i) => (
              <th key={i} scope="col">
                {h}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>{rows.map((r) => r.row)}</tbody>
      </table>
    </div>
  );
}

/** The whole table, in its window, with a search by name. */
function Searched({ head, rows }: { head: string[]; rows: Named[] }) {
  const [text, setText] = useState("");
  const found = rows.filter((r) => holds(text, r.name));
  return (
    <>
      <div className="list-tools">
        <SearchBox
          label="Search by name"
          placeholder="Search by name"
          value={text}
          onChange={setText}
        />
        <span className="label list-count">
          {found.length} of {rows.length}
        </span>
      </div>
      <Table head={head} rows={found} />
    </>
  );
}

/**
 * A table's first `short` rows on the page; the whole of it opens in a
 * window of its own.
 */
export function LongTable(props: {
  title: string;
  head: string[];
  rows: Named[];
  short: number;
}) {
  const { title, head, rows, short } = props;
  return (
    <>
      <Table head={head} rows={rows.slice(0, short)} />
      {rows.length > short && (
        <MoreList label={`+ ${String(rows.length - short)} more`} title={title}>
          <Searched head={head} rows={rows} />
        </MoreList>
      )}
    </>
  );
}
