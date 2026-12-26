import { use, useState } from "react";
import type { CategoriesPage } from "../../api";
import { RangeContext, type ShownRange } from "../../shell/RangeContext";
import type { Open } from "./CategoryDialogs";
import { cards, type CardKey } from "./overview";
import { OverviewCards } from "./OverviewCards";
import { OverviewDetail } from "./OverviewDetail";
import { useOverview } from "./useOverview";

interface Props {
  page: CategoriesPage;
  show: (open: Open) => void;
}

function Shown({ page, show, shown }: Props & { shown: ShownRange }) {
  const { kind, day } = shown.range;
  const { value, error } = useOverview(kind, day, page);
  const [picked, setPicked] = useState<CardKey | null>(null);
  if (value === null)
    return error === null ? null : <p className="error">{error}</p>;
  const all = cards(page, value);
  // The card with the most time, until one is picked.
  const chosen = all.find((c) => c.key === picked)?.key ?? all[0]?.key;
  return (
    <>
      {error && <p className="error">{error}</p>}
      <OverviewCards
        page={page}
        overview={value}
        chosen={chosen}
        onChoose={setPicked}
      />
      <OverviewDetail page={page} overview={value} of={chosen} show={show} />
    </>
  );
}

/** Where the time of the dashboard's range went (SPEC §9.5). */
export function OverviewPart(props: Props) {
  const shown = use(RangeContext);
  return shown && <Shown {...props} shown={shown} />;
}
