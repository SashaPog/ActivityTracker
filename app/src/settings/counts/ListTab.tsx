import { useState } from "react";
import {
  countsAdd,
  countsChange,
  countsHidePast,
  countsTurn,
  type CountEntry,
  type CountList,
  type CountPart,
  type Counts,
} from "../../api";
import { EntryName } from "./EntryName";
import { SwitchRow } from "../SwitchRow";
import { LongTable } from "./LongTable";
import { LIST_NAMES, PARTS } from "./text";

const SHORT = 8;

interface Props {
  part: CountPart;
  list: CountList;
  counts: Counts;
  save: (change: Promise<void>) => void;
}

/** One list: whether it works, and what is in it. */
export function ListTab(props: Props) {
  const { part, list, counts } = props;
  const title = LIST_NAMES[list];
  const rows = counts[list];
  return (
    <section className="card settings-card" aria-label={title}>
      <h2>{title}</h2>
      <p className="settings-note">{PARTS[part].hints[list]}</p>
      <Turn {...props} />
      <Past {...props} />
      <AddName {...props} />
      {rows.length === 0 ? (
        <p className="settings-note">The list is empty.</p>
      ) : (
        <LongTable
          title={title}
          head={[PARTS[part].means[list], ""]}
          short={SHORT}
          rows={rows.map((e) => ({
            name: e.name,
            row: <Row key={`${e.kind}-${String(e.id)}`} entry={e} {...props} />,
          }))}
        />
      )}
    </section>
  );
}

function Turn({ part, list, counts, save }: Props) {
  const on = counts.working === list;
  const other = !on && counts.working;
  return (
    <>
      <div className={on ? "cnt-status on" : "cnt-status"}>
        <span>
          This list is <strong>{on ? "on" : "off"}</strong>
          {on ? "." : ". It changes nothing."}
        </span>
        <button
          type="button"
          className={on ? "control" : "control primary"}
          onClick={() => {
            save(countsTurn(part, on ? null : list));
          }}
        >
          {on ? "Turn off" : "Turn on"}
        </button>
      </div>
      {list === "allow" && (
        <p className="settings-note cnt-warning">{PARTS[part].warning}</p>
      )}
      {other && (
        <p className="settings-note">
          Turning this one on turns the {LIST_NAMES[other].toLowerCase()} off:
          only one works.
        </p>
      )}
    </>
  );
}

/** What the list does to time that is already recorded. */
function Past({ part, list, counts, save }: Props) {
  if (part === "passive") {
    return (
      <p className="settings-note">
        Applies from now on: past time is not changed.
      </p>
    );
  }
  return (
    <SwitchRow
      label="Also hide past time"
      hint="While this list is on, what it keeps out is not shown for past days either. Nothing is deleted: turn it off to see it again."
      checked={counts.hides_past.includes(list)}
      onChange={(on) => {
        save(countsHidePast(list, on));
      }}
    />
  );
}

function AddName({ part, list, counts, save }: Props) {
  const [name, setName] = useState("");
  const options = `cnt-apps-${part}`;
  return (
    <form
      className="cnt-bar"
      onSubmit={(e) => {
        e.preventDefault();
        if (name.trim() === "") return;
        save(countsAdd(part, list, name));
        setName("");
      }}
    >
      <input
        className="control"
        list={options}
        placeholder="App or site to add"
        aria-label="App or site to add"
        value={name}
        onChange={(e) => {
          setName(e.target.value);
        }}
      />
      <datalist id={options}>
        {counts.apps.map((app, i) => (
          <option key={i} value={app} />
        ))}
      </datalist>
      <button type="submit" className="control">
        Add
      </button>
    </form>
  );
}

function Row({ part, list, save, entry }: Props & { entry: CountEntry }) {
  return (
    <tr>
      <td className="cnt-name">
        <EntryName name={entry.name} site={entry.kind === "site"} />
      </td>
      <td className="cnt-actions">
        <button
          type="button"
          className="show-more"
          aria-label={`Remove ${entry.name}`}
          onClick={() => {
            const site = entry.kind === "site";
            const at = { part, list, site, id: entry.id, listed: false };
            save(countsChange(at));
          }}
        >
          Remove
        </button>
      </td>
    </tr>
  );
}
