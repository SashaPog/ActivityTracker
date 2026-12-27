import { SiteTile } from "../../site/SiteTile";
import { letterTile, siteTile } from "../../site/badge";

/** A thing's badge and name, as the tables show it. */
export function EntryName({ name, site }: { name: string; site?: boolean }) {
  return (
    <span className="cnt-named">
      <SiteTile tile={site ? siteTile(name) : letterTile(name)} />
      <span>{name}</span>
    </span>
  );
}
