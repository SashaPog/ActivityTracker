import {
  countsChange,
  type CountList,
  type CountPart,
  type Counts,
  type CountSeen,
} from "../../api";
import { EntryName } from "./EntryName";
import { LongTable } from "./LongTable";
import { LIST_NAMES, PARTS, sameEntry, seenGroups, seenText } from "./text";

const SHORT = 5;
const LISTS: CountList[] = ["block", "allow"];

interface Props {
  part: CountPart;
  counts: Counts;
  save: (change: Promise<void>) => void;
}

/** What was recorded lately, to put into a list. */
export function SeenTab({ part, counts, save }: Props) {
  const column = PARTS[part].column;
  const groups = seenGroups(counts.seen);
  return (
    <>
      <p className="cnt-note">
        What was recorded lately. Adding to a list does not turn the list on.
      </p>
      {groups.length === 0 && <p className="cnt-note">Nothing yet.</p>}
      {groups.map(([title, rows]) => (
        <section key={title} className="card settings-card" aria-label={title}>
          <h2>{title}</h2>
          <LongTable
            title={title}
            head={["Name", column, ""]}
            short={SHORT}
            rows={rows.map((s) => ({
              name: s.entry.name,
              row: (
                <SeenRow
                  key={s.entry.id}
                  seen={s}
                  {...{ part, counts, save }}
                />
              ),
            }))}
          />
        </section>
      ))}
    </>
  );
}

function SeenRow({ part, counts, save, seen }: Props & { seen: CountSeen }) {
  const { entry } = seen;
  return (
    <tr>
      <td className="cnt-name">
        <EntryName name={entry.name} site={entry.kind === "site"} />
      </td>
      <td data-label={PARTS[part].column}>
        <span className="cnt-dot" aria-hidden="true" />
        {seenText(seen)}
      </td>
      <td className="cnt-actions">
        {LISTS.map((list) => {
          const has = counts[list].some((e) => sameEntry(e, entry));
          const name = LIST_NAMES[list].toLowerCase();
          return (
            <button
              key={list}
              type="button"
              className="show-more"
              disabled={has}
              aria-label={`${has ? "In" : "Add to"} ${name}: ${entry.name}`}
              onClick={() => {
                const site = entry.kind === "site";
                const at = { part, list, site, id: entry.id, listed: true };
                save(countsChange(at));
              }}
            >
              {has ? "In" : "Add to"} {name}
            </button>
          );
        })}
      </td>
    </tr>
  );
}
