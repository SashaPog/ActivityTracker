import { categoriesLevels } from "../../api";
import { useSave } from "../../settings/pageState";

/** The names of the five productivity levels, changed in place. */
export function LevelsCard({
  levels,
  onChanged,
}: {
  levels: string[];
  onChanged: () => void;
}) {
  const { error, save } = useSave();
  const rename = (level: number, name: string) => {
    const trimmed = name.trim();
    if (trimmed === "" || trimmed === levels[level]) return;
    const names = levels.map((n, i) => (i === level ? trimmed : n));
    save(categoriesLevels(names), onChanged);
  };
  return (
    <section className="card settings-card" aria-label="Productivity levels">
      <h2>Productivity levels</h2>
      <p className="settings-note">
        Always five, in this order. Rename them to your words.
      </p>
      <ol className="cats-list">
        {levels.map((name, level) => (
          <li key={`${String(level)} ${name}`} className="cats-row">
            <i
              className="cats-swatch"
              style={{ background: `var(--level-${String(level)})` }}
            />
            <input
              className="control cats-name"
              aria-label={`Name of level ${String(level + 1)}`}
              defaultValue={name}
              maxLength={40}
              onBlur={(e) => {
                rename(level, e.target.value);
              }}
              onKeyDown={(e) => {
                if (e.key === "Enter") rename(level, e.currentTarget.value);
              }}
            />
          </li>
        ))}
      </ol>
      {error && <p className="error">{error}</p>}
    </section>
  );
}
