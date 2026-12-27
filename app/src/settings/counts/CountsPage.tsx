import { useCallback, useState } from "react";
import { countsGet, type CountPart } from "../../api";
import { usePage } from "../pageState";
import { AppsTab } from "./AppsTab";
import { ListTab } from "./ListTab";
import { RulesTab } from "./RulesTab";
import { SeenTab } from "./SeenTab";
import { LIST_NAMES, PARTS } from "./text";
import "./counts.css";

type Tab = "rules" | "seen" | "apps" | "block" | "allow";

const TABS: Record<CountPart, [Tab, string][]> = {
  passive: [
    ["rules", "Rules"],
    ["seen", "Seen lately"],
    ["apps", "Apps and games"],
    ["block", LIST_NAMES.block],
    ["allow", LIST_NAMES.allow],
  ],
  background: [
    ["rules", "Rules"],
    ["seen", "Seen lately"],
    ["block", LIST_NAMES.block],
    ["allow", LIST_NAMES.allow],
  ],
};

/** Settings → Passive or Background (task 7.12.4). */
function CountsPage({ part }: { part: CountPart }) {
  const [tab, setTab] = useState<Tab>("rules");
  const load = useCallback(() => countsGet(part), [part]);
  const page = usePage(load);
  const counts = page.value;
  const save = (change: Promise<void>) => {
    page.save(change, page.reload);
  };

  return (
    <>
      <p className="settings-note">{PARTS[part].intro}</p>
      <div
        className="segmented fit"
        role="group"
        aria-label={PARTS[part].title}
      >
        {TABS[part].map(([id, label]) => (
          <button
            key={id}
            type="button"
            aria-pressed={tab === id}
            onClick={() => {
              setTab(id);
            }}
          >
            {label}
            {counts?.working === id && " (on)"}
          </button>
        ))}
      </div>
      {page.error && <p className="error">{page.error}</p>}
      {tab === "apps" && <AppsTab />}
      {counts && tab === "rules" && <RulesTab part={part} counts={counts} />}
      {counts && tab === "seen" && (
        <SeenTab part={part} counts={counts} save={save} />
      )}
      {counts && (tab === "block" || tab === "allow") && (
        <ListTab key={tab} {...{ part, counts, save }} list={tab} />
      )}
    </>
  );
}

export function PassivePage() {
  return <CountsPage part="passive" />;
}

export function BackgroundPage() {
  return <CountsPage part="background" />;
}
