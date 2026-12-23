import { createContext, useContext, type ReactNode } from "react";
import type { FocusState, NowLabel, WidgetPayload } from "../api";
import { formatDuration } from "../format";
import { siteTile } from "../site/badge";
import { SiteTile } from "../site/SiteTile";
import { type TextPart, whoParts } from "./appLine";

/** Overlay durations with seconds (task 4.7.2, `show_seconds`). */
export const Seconds = createContext(true);

export function useSeconds(): boolean {
  return useContext(Seconds);
}

export function useDur(): (ms: number) => string {
  const seconds = useSeconds();
  return (ms) => formatDuration(ms, { seconds });
}

/**
 * One line of parts that fits its box: the app name shrinks (with "…")
 * first, then the site; times never shrink (task 4.7.1).
 */
export function Fit({
  className,
  parts,
}: {
  className: string;
  parts: TextPart[];
}) {
  return (
    <span className={`ov-fit ${className}`}>
      {parts.map((p, i) =>
        p.fit === "site" ? (
          // The site's badge, in the same color as everywhere (task 4.6.2).
          <span key={i} className="ov-fit-site">
            <SiteTile tile={siteTile(p.text)} small />
            {p.text}
          </span>
        ) : (
          <span key={i} className={`ov-fit-${p.fit}`}>
            {p.text}
          </span>
        ),
      )}
    </span>
  );
}

/** Dot + name: the app in front (or alias / Private time / Desktop / Away). */
export function Who({
  label,
  site,
  state,
  siteOnly = false,
}: {
  label: NowLabel | null;
  /** The tab's domain with a browser in front (task 4.6.1). */
  site: string | null;
  state: FocusState | null;
  /** The site replaces the browser name (pill, task 4.10.2). */
  siteOnly?: boolean;
}) {
  if (!label) return null;
  return (
    <>
      <span className={`ov-dot ${state ?? "away"}`} />
      <Fit className="ov-name" parts={whoParts(label, site, siteOnly)} />
    </>
  );
}

/** The header row of a panel: who is in front, and `children` at its end. */
export function Head({
  w,
  children,
}: {
  w: WidgetPayload;
  children?: ReactNode;
}) {
  if (!w.label) return null;
  return (
    <div className="ov-head">
      <Who label={w.label} site={w.site} state={w.state} />
      {children}
    </div>
  );
}
