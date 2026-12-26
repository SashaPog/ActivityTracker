import type { Manifest } from "../shell/manifest";
import { background } from "./background/manifest";
import { browser } from "./browser/manifest";
import { categories } from "./categories/manifest";
import { core } from "./core/manifest";
import { overlay } from "./overlay/manifest";
import { privacy } from "./privacy/manifest";
import { reports } from "./reports/manifest";
import { timeline } from "./timeline/manifest";

/**
 * Every UI module. Nav, Settings and the dashboard go through this list;
 * only the modules know their own cards and pages. One module never imports
 * another (an ESLint rule, `docs/QUALITY.md`).
 */
export const MANIFESTS: readonly Manifest[] = [
  core,
  browser,
  background,
  categories,
  overlay,
  privacy,
  reports,
  timeline,
];
