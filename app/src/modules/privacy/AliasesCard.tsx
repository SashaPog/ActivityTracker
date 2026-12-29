import { aliasDelete, aliasRename, type Alias } from "../../api";
import { useSave } from "../../settings/pageState";
import { IconButton } from "../../shell/IconButton";
import { icons } from "../../shell/icons";
import { AliasCategory, useAliasCategories } from "./AliasCategory";
import { ShortList } from "../../shell/ShortList";

/** One alias: its name is changed in place. */
function AliasRow(props: {
  alias: Alias;
  save: (change: Promise<void>) => void;
  categories: ReturnType<typeof useAliasCategories>;
}) {
  const { alias, save, categories } = props;
  const rename = (name: string) => {
    if (name.trim() !== alias.name) save(aliasRename(alias.id, name));
  };
  return (
    <li>
      <input
        className="control privacy-alias"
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
      {categories && (
        <AliasCategory id={alias.id} name={alias.name} page={categories} />
      )}
      <IconButton
        label={`Delete ${alias.name}`}
        icon={icons.trash}
        onClick={() => {
          save(aliasDelete(alias.id));
        }}
      />
    </li>
  );
}

export function AliasesCard(props: {
  aliases: Alias[];
  onChanged: () => void;
}) {
  const { aliases, onChanged } = props;
  const { error, save } = useSave();
  const categories = useAliasCategories();
  return (
    <section className="card settings-card" aria-label="Aliases">
      <h2>Aliases</h2>
      {aliases.length === 0 && <p className="settings-note">None yet.</p>}
      <ShortList items={aliases} words={(a) => [a.name]} title="Aliases">
        {(found) => (
          <ul className="privacy-list">
            {found.map((a) => (
              <AliasRow
                // A new name gives a new field.
                key={`${String(a.id)} ${a.name}`}
                alias={a}
                categories={categories}
                save={(change) => {
                  save(change, onChanged);
                }}
              />
            ))}
          </ul>
        )}
      </ShortList>
      {error && <p className="error">{error}</p>}
    </section>
  );
}
