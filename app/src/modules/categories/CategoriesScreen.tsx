import { useState } from "react";
import "../../settings/settings.css";
import "./categories.css";
import "./edit.css";
import type { CategoriesPage } from "../../api";
import { CategoriesHeader, type Part } from "./CategoriesHeader";
import { CategoryDialogs, type Open } from "./CategoryDialogs";
import { OverviewPart } from "./OverviewPart";
import { PartLoading } from "./PartState";
import { ProductivityPart } from "./ProductivityPart";
import { RulesList } from "./RulesList";
import { TreePart } from "./TreePart";
import { UncategorizedPart } from "./UncategorizedPart";
import { LoadingScreen } from "../../shell/Loading";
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
  if (part === "productivity") return <ProductivityPart page={rest.page} />;
  if (part === "tree") return <TreePart {...rest} />;
  if (part === "uncategorized")
    return <UncategorizedPart page={rest.page} show={rest.show} />;
  return <RulesList page={rest.page} show={rest.show} />;
}

/** What each piece of time was, and how useful it was (SPEC §9.5). */
export function CategoriesScreen() {
  const { page, error, reload } = useCategories();
  const [part, setPart] = useState<Part>("overview");
  const [open, setOpen] = useState<Open | null>(null);
  if (page === null)
    return (
      <LoadingScreen title="Categories" error={error}>
        <PartLoading />
      </LoadingScreen>
    );
  const close = () => {
    setOpen(null);
  };
  return (
    <>
      <CategoriesHeader
        part={part}
        onPart={setPart}
        page={page}
        onUndone={reload}
      />
      {error && <p className="error">{error}</p>}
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
