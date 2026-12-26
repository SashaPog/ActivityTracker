import type { CategoriesPage, CategoryChange, CategoryMove } from "../../api";
import { formatDuration } from "../../format";
import { categoryName } from "./tree";
import { usePreview } from "./usePreview";

/** "Video (Distracting)": the level is said only when it changes. */
function side(page: CategoriesPage, move: CategoryMove, end: "from" | "to") {
  const name = categoryName(page.categories, move[end].category);
  if (move.from.level === move.to.level) return name;
  return `${name} (${page.levels[move[end].level] ?? ""})`;
}

/** What saving `change` would do to the recorded time. */
export function PreviewList({
  change,
  page,
}: {
  change: CategoryChange | null;
  page: CategoriesPage;
}) {
  const { preview, error } = usePreview(change);
  if (change === null) return null;
  if (error) return <p className="error">{error}</p>;
  if (preview === null) return <p className="settings-note">Counting…</p>;
  const covers = change.kind === "save_rule" && (
    <p className="settings-note">
      Over all days the rule matches {formatDuration(preview.covers_ms)}.
    </p>
  );
  if (preview.moves.length === 0)
    return (
      <>
        {covers}
        <p className="settings-note">No recorded time moves.</p>
      </>
    );
  return (
    <>
      {covers}
      <p className="settings-note">What moves, over all days:</p>
      <ul className="cats-preview" aria-label="Preview">
        {preview.moves.map((m) => {
          const from = side(page, m, "from");
          const to = side(page, m, "to");
          return (
            <li key={`${from} ${to}`}>
              <span>
                {from} → {to}
              </span>
              <span className="cats-time">{formatDuration(m.ms)}</span>
            </li>
          );
        })}
      </ul>
    </>
  );
}
