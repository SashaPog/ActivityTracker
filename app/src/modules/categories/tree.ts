import type { Category } from "../../api";

/** A category with how deep in the tree it stands (0: top level). */
export interface Placed {
  category: Category;
  depth: number;
}

export function childrenOf(all: Category[], parent: number | null): Category[] {
  return all.filter((c) => c.parent === parent);
}

/** The tree from top to bottom: each category, then its children. */
export function placed(
  all: Category[],
  parent: number | null = null,
  depth = 0,
): Placed[] {
  return childrenOf(all, parent).flatMap((category) => [
    { category, depth },
    ...placed(all, category.id, depth + 1),
  ]);
}

/** `id` and every category under it. */
export function family(all: Category[], id: number): number[] {
  return [id, ...childrenOf(all, id).flatMap((c) => family(all, c.id))];
}

/** Whether `id` may become a child of `parent`: not of itself or its own. */
export function canMove(
  all: Category[],
  id: number,
  parent: number | null,
): boolean {
  const now = all.find((c) => c.id === id);
  if (now === undefined || now.parent === parent) return false;
  return parent === null || !family(all, id).includes(parent);
}

export function categoryName(all: Category[], id: number | null): string {
  return all.find((c) => c.id === id)?.name ?? "Uncategorized";
}

/** "Work › Programming": what tells two children of one name apart. */
export function categoryPath(all: Category[], id: number): string {
  const category = all.find((c) => c.id === id);
  if (category === undefined) return "";
  return category.parent === null
    ? category.name
    : `${categoryPath(all, category.parent)} › ${category.name}`;
}
