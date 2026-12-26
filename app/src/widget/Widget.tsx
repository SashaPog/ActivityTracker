import { useEffect } from "react";
import { widgetClose, widgetToday, type WidgetToday } from "../api";
import { formatDuration, STATE_LABELS } from "../format";
import { usePage } from "../settings/pageState";

function Numbers({ today }: { today: WidgetToday }) {
  const blocks = ["Browser", "Apps", "Games"];
  return (
    <>
      <div className="widget-big">{formatDuration(today.used_ms)}</div>
      <div className="widget-states">
        {(["active", "passive", "afk"] as const).map((s, i) => (
          <span key={s}>
            {STATE_LABELS[s]} {formatDuration(today.state_ms[i] ?? 0)}
          </span>
        ))}
      </div>
      <dl className="widget-blocks">
        {blocks.map((name, i) => (
          <div key={name}>
            <dt>{name}</dt>
            <dd>{formatDuration(today.block_ms[i] ?? 0)}</dd>
          </div>
        ))}
      </dl>
      {today.now && <div className="widget-now">Now: {today.now}</div>}
    </>
  );
}

/** Today in Compact, near the tray (SPEC §9.8). */
export function Widget() {
  const { value, error } = usePage(widgetToday, { refreshMs: 1000 });
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") void widgetClose(false);
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
    };
  }, []);
  return (
    <main className="widget">
      <header>
        <h1>Used today</h1>
        <button type="button" onClick={() => void widgetClose(true)}>
          Open dashboard
        </button>
      </header>
      {value && <Numbers today={value} />}
      {error && <p className="widget-now">{error}</p>}
    </main>
  );
}
