import { drawn } from "../../site/color";
import type { ReactNode } from "react";
import "../../settings/settings.css";
import "./categories.css";
import type { CategoriesOverview, CategoriesPage, DayKey } from "../../api";
import { useDashboardView } from "../../dashboard/DashboardView";
import type { RangeKind } from "../../range";
import { cards } from "./overview";
import { BoneRows, LoadingCard } from "../../shell/Loading";
import { ProductivityBar } from "./ProductivityBar";
import { ShareCard } from "./ShareCard";
import { largest, shares, type Share } from "./shares";
import { useCategories } from "./useCategories";
import { useOverview } from "./useOverview";

/** How many categories the donut names; the rest are "Other". */
const SHOWN = 6;

/** The top categories, and what has none, as parts of the used time. */
function byCategory(page: CategoriesPage, overview: CategoriesOverview) {
  const parts = cards(page, overview).map((c) => ({
    name: c.name,
    color: drawn(c.color),
    ms: c.ms,
  }));
  return shares(
    largest(
      parts.filter((p) => p.ms > 0),
      SHOWN,
    ),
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

/** Both cards ask for the same: the page and the range's totals. */
function useShares(kind: RangeKind, day: DayKey) {
  const { page, error } = useCategories();
  const { isCurrent } = useDashboardView();
  const overview = useOverview(kind, day, page, isCurrent);
  return {
    page,
    overview: overview.value,
    error: error ?? overview.error,
  };
}

type Parts = (page: CategoriesPage, overview: CategoriesOverview) => Share[];

type Pane = { title: string; className: string };

const SHARE: Pane = { title: "Categories", className: "cats-share" };
const LEVELS: Pane = { title: "Productivity", className: "productivity" };

function Waiting(props: Pane & { error?: string | null }) {
  return (
    <LoadingCard {...props}>
      <BoneRows rows={4} />
    </LoadingCard>
  );
}

function Loaded(props: {
  title: string;
  className: string;
  kind: RangeKind;
  day: DayKey;
  parts: Parts;
  Card: (props: { parts: Share[] }) => ReactNode;
}) {
  const { title, className, kind, day, parts, Card } = props;
  const { page, overview, error } = useShares(kind, day);
  if (page === null || overview === null)
    return <Waiting title={title} className={className} error={error} />;
  return <Card parts={parts(page, overview)} />;
}

/** The dashboard's category shares (SPEC §9.2). */
export function CategoryCards({ off }: { off: boolean }) {
  const { kind, day } = useDashboardView();
  if (off) return null;
  if (day === null) return <Waiting {...SHARE} />;
  return (
    <Loaded
      {...SHARE}
      kind={kind}
      day={day}
      parts={byCategory}
      Card={ShareCard}
    />
  );
}

/** Detailed: the productivity of the range. */
export function ProductivityCard({ off }: { off: boolean }) {
  const { kind, day } = useDashboardView();
  if (off) return null;
  if (day === null) return <Waiting {...LEVELS} />;
  return (
    <Loaded
      {...LEVELS}
      kind={kind}
      day={day}
      parts={byLevel}
      Card={ProductivityBar}
    />
  );
}
