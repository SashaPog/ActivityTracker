import { icons } from "../shell/icons";
import type { SettingsPageEntry } from "../shell/manifest";
import { isFound, SearchContext } from "./search";
import { PageBody } from "./PageBody";

/**
 * The rows of every page that hold what is typed, working right here; and
 * the pages without such rows (lists, texts) that are about it, as links.
 */
export function SearchResults(props: {
  pages: SettingsPageEntry[];
  query: string;
  onOpen: (page: string) => void;
}) {
  const { pages, query, onOpen } = props;
  return (
    <div className="settings-page settings-results">
      <SearchContext value={query}>
        {pages.map((p) => {
          const about = isFound(`${p.label} ${p.words ?? ""}`, query);
          return (
            <section key={p.id} className="settings-found" aria-label={p.label}>
              <button
                type="button"
                className="settings-found-page"
                data-about={about || undefined}
                title={`Open ${p.label}`}
                onClick={() => {
                  onOpen(p.id);
                }}
              >
                {p.label}
                {icons.next}
              </button>
              {p.rows !== false && <PageBody page={p} />}
            </section>
          );
        })}
      </SearchContext>
      <p className="settings-none">
        No setting is called that. Try another word, such as “seconds” or “AFK”.
      </p>
    </div>
  );
}
