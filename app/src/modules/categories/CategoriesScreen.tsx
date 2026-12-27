import { useState } from "react";
import "../../settings/settings.css";
import "./categories.css";
import type { CategoriesPage } from "../../api";
import { CategoriesHeader, type Part } from "./CategoriesHeader";
import { CategoryDialogs, type Open } from "./CategoryDialogs";
import { OverviewPart } from "./OverviewPart";
import { RulesList } from "./RulesList";
import { RulesTest } from "./RulesTest";
import { TreePart } from "./TreePart";
import { UncategorizedPart } from "./UncategorizedPart";
import { useCategories } from "./useCategories";

function PartView(props: {
  part: Part;
  page: CategoriesPage;
  show: (open: Open) => void;
  reload: () => void;
}) {
  const { part, ...rest } = props;
  if (part === "overview")
    return <OverviewPart page={rest.page} show={rest.show} />;
  if (part === "tree") return <TreePart {...rest} />;
  if (part === "uncategorized")
    return <UncategorizedPart page={rest.page} show={rest.show} />;
  return (
    <>
      <RulesTest page={rest.page} />
      <RulesList page={rest.page} show={rest.show} />
    </>
  );
}

/** What each piece of time was, and how useful it was (SPEC §9.5). */
export function CategoriesScreen() {
  const { page, error, reload } = useCategories();
  const [part, setPart] = useState<Part>("overview");
  const [open, setOpen] = useState<Open | null>(null);
  if (page === null)
    return error === null ? null : <p className="error">{error}</p>;
  const close = () => {
    setOpen(null);
  };
  return (
    <>
      <CategoriesHeader
        part={part}
        onPart={setPart}
        canUndo={page.undo_steps > 0}
        onUndone={reload}
      />
      {error && <p className="error">{error}</p>}
      <p className="settings-note cats-explain">
        A category is a folder for your time; a rule decides what goes into it.
        Add rules under Edit → Rules, or with “Move…” next to an app or site.
      </p>
      <PartView part={part} page={page} show={setOpen} reload={reload} />
      {open && (
        <CategoryDialogs
          open={open}
          page={page}
          onDone={() => {
            close();
            reload();
          }}
          onClose={close}
        />
      )}
    </>
  );
}
