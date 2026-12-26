import { categoriesAlias, categoriesGet, type CategoriesPage } from "../../api";
import { usePage, useSave } from "../../settings/pageState";
import { useModules } from "../../shell/ModulesContext";
import { isOn } from "../../shell/modules";

/** The categories and each alias's own, while that module is on. */
export function useAliasCategories(): CategoriesPage | null {
  const { modules } = useModules();
  const on = isOn(modules, "categories");
  const { value } = usePage(on ? categoriesGet : nothing);
  return value;
}

const nothing = () => Promise.resolve(null);

/** The category an alias's time takes (SPEC §5.3.1). */
export function AliasCategory(props: {
  id: number;
  name: string;
  page: CategoriesPage;
}) {
  const { id, name, page } = props;
  const { error, save } = useSave();
  const own = page.aliases.find((a) => a.id === id)?.category;
  return (
    <>
      <select
        className="control"
        aria-label={`Category of ${name}`}
        defaultValue={own ?? ""}
        onChange={(e) => {
          const picked = e.target.value;
          save(categoriesAlias(id, picked === "" ? null : Number(picked)));
        }}
      >
        <option value="">No category</option>
        {page.categories.map((c) => (
          <option key={c.id} value={c.id}>
            {c.name}
          </option>
        ))}
      </select>
      {error && <span className="error">{error}</span>}
    </>
  );
}
