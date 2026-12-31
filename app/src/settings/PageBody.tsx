import { MANIFESTS } from "../modules";
import type { SettingsPageEntry } from "../shell/manifest";
import { useModules } from "../shell/ModulesContext";
import { settingsCards } from "../shell/modules";

/** A page: its component, or the cards that name it. */
export function PageBody({ page }: { page: SettingsPageEntry }) {
  const { modules } = useModules();
  if (page.Page) return <page.Page />;
  return settingsCards(MANIFESTS, modules, page.id).map(({ id, Card }) => (
    <Card key={id} />
  ));
}
