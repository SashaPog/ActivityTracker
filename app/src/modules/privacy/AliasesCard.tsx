import { aliasDelete, aliasRename, type Alias } from "../../api";
import { useSave } from "../../settings/pageState";

/** One alias: its name is changed in place. */
function AliasRow(props: {
  alias: Alias;
  save: (change: Promise<void>) => void;
}) {
  const { alias, save } = props;
  const rename = (name: string) => {
    if (name.trim() !== alias.name) save(aliasRename(alias.id, name));
  };
  return (
    <li>
      <input
        className="control privacy-pattern"
        aria-label={`Name of ${alias.name}`}
        defaultValue={alias.name}
        maxLength={100}
        onBlur={(e) => {
          rename(e.target.value);
        }}
        onKeyDown={(e) => {
          if (e.key === "Enter") rename(e.currentTarget.value);
        }}
      />
      <button
        type="button"
        className="control"
        aria-label={`Delete ${alias.name}`}
        onClick={() => {
          save(aliasDelete(alias.id));
        }}
      >
        Delete
      </button>
    </li>
  );
}

export function AliasesCard(props: {
  aliases: Alias[];
  onChanged: () => void;
}) {
  const { aliases, onChanged } = props;
  const { error, save } = useSave();
  return (
    <section className="card settings-card" aria-label="Aliases">
      <h2>Aliases</h2>
      {aliases.length === 0 && <p className="settings-note">None yet.</p>}
      <ul className="privacy-list">
        {aliases.map((a) => (
          <AliasRow
            // A new name gives a new field.
            key={`${String(a.id)} ${a.name}`}
            alias={a}
            save={(change) => {
              save(change, onChanged);
            }}
          />
        ))}
      </ul>
      {error && <p className="error">{error}</p>}
    </section>
  );
}
