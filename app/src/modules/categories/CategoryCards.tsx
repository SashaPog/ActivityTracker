import "../../settings/settings.css";
import "./categories.css";
import type { CategoriesOverview, CategoriesPage, DayKey } from "../../api";
import { useDashboardView } from "../../dashboard/DashboardView";
import type { RangeKind } from "../../range";
import { cards } from "./overview";
import { ShareCard } from "./ShareCard";
import { shares } from "./shares";
import { useCategories } from "./useCategories";
import { useOverview } from "./useOverview";

/** The top categories, and what has none, as parts of the used time. */
function byCategory(page: CategoriesPage, overview: CategoriesOverview) {
  return shares(
    cards(page, overview).map((c) => ({
      name: c.name,
      color: c.color ?? "var(--track-strong)",
      ms: c.ms,
    })),
  );
}

function byLevel(page: CategoriesPage, overview: CategoriesOverview) {
  return shares(
    overview.levels.map((ms, level) => ({
      name: page.levels[level] ?? "",
      color: `var(--level-${String(level)})`,
      ms,
    })),
  );
}

function Cards({ kind, day }: { kind: RangeKind; day: DayKey }) {
  const { page, error } = useCategories();
  const overview = useOverview(kind, day, page);
  const failed = error ?? overview.error;
  if (page === null || overview.value === null)
    return failed === null ? null : <p className="error">{failed}</p>;
  return (
    <>
      <ShareCard title="Categories" parts={byCategory(page, overview.value)} />
      <ShareCard title="Productivity" parts={byLevel(page, overview.value)} />
    </>
  );
}

/** The dashboard's category share and productivity (SPEC §9.2). */
export function CategoryCards({ off }: { off: boolean }) {
  const { kind, day } = useDashboardView();
  return off || day === null ? null : <Cards kind={kind} day={day} />;
}
