import type { ComponentType } from "react";
import type { WidgetPayload } from "../../api";
import { Blocks } from "./Blocks";
import { Card } from "./Card";
import { Categories } from "./Categories";
import { Pill } from "./Pill";

/**
 * The component of each widget, by its id in the widget table
 * (`tracker-overlay/src/table.rs`). A new widget is an entry there and one
 * line here.
 */
export const WIDGET_VIEWS: Partial<
  Record<string, ComponentType<{ w: WidgetPayload }>>
> = {
  pill: Pill,
  card: Card,
  blocks: Blocks,
  categories: Categories,
};
