import type { ModuleInfo } from "../api";
import type { ShownStats } from "../dashboard/live";
import type {
  DashboardArea,
  DashboardCardEntry,
  Manifest,
  NavEntry,
  SettingsCardEntry,
  SettingsPageEntry,
} from "./manifest";

/**
 * Whether the module `key` runs. A module with no switch (or none given)
 * always does, and so does everything while the rows are not known: a page
 * that cannot load them must not lose its parts.
 */
export function isOn(modules: ModuleInfo[], key: string | undefined): boolean {
  if (key === undefined) return true;
  const row = modules.find((m) => m.key === key);
  return row === undefined || row.in_effect;
}

const byOrder = <T extends { order: number }>(a: T, b: T) => a.order - b.order;

/** What `pick` takes from the manifests whose module runs, in order. */
function fromActive<T extends { order: number }>(
  all: readonly Manifest[],
  modules: ModuleInfo[],
  pick: (m: Manifest) => T[] | undefined,
): T[] {
  return all
    .filter((m) => isOn(modules, m.module))
    .flatMap((m) => pick(m) ?? [])
    .sort(byOrder);
}

export function navEntries(
  all: readonly Manifest[],
  modules: ModuleInfo[],
): NavEntry[] {
  return fromActive(all, modules, (m) => m.nav);
}

/** The Settings pages; `modules` also tells a page whether it is worth showing. */
export function settingsPages(
  all: readonly Manifest[],
  modules: ModuleInfo[],
): SettingsPageEntry[] {
  return fromActive(all, modules, (m) => m.settingsPages).filter(
    (p) => p.show?.(modules.length) ?? true,
  );
}

export function settingsCards(
  all: readonly Manifest[],
  modules: ModuleInfo[],
  page: string,
): SettingsCardEntry[] {
  return fromActive(all, modules, (m) => m.settingsCards).filter(
    (c) => c.page === page,
  );
}

/**
 * The cards of `area` for `stats`: those of a module that runs, and those of
 * one that is off while the range still holds its time.
 */
export function dashboardCards(
  all: readonly Manifest[],
  modules: ModuleInfo[],
  stats: ShownStats,
  area: DashboardArea,
): DashboardCardEntry[] {
  return all
    .flatMap((m) => {
      const on = isOn(modules, m.module);
      return (m.cards ?? []).filter(
        (c) => c.area === area && (on || c.hasData?.(stats) === true),
      );
    })
    .sort(byOrder);
}
