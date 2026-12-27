import type { ReactNode } from "react";
import { MoreList } from "../../shell/MoreList";

/**
 * A table's first `short` rows on the page; the whole of it opens in a
 * window of its own.
 */
export function LongTable(props: {
  title: string;
  head: string[];
  rows: ReactNode[];
  short: number;
}) {
  const { title, head, rows, short } = props;
  const table = (shown: ReactNode[]) => (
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
        <tbody>{shown}</tbody>
      </table>
    </div>
  );
  return (
    <>
      {table(rows.slice(0, short))}
      {rows.length > short && (
        <MoreList label={`+ ${String(rows.length - short)} more`} title={title}>
          {table(rows)}
        </MoreList>
      )}
    </>
  );
}
