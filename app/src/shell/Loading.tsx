import type { ReactNode } from "react";
import "./loading.css";

/** A grey plate where a word or a number will stand. */
export function Bone({ width = "4em" }: { width?: string }) {
  return <span className="bone" style={{ width }} aria-hidden="true" />;
}

const WIDTHS = ["58%", "44%", "51%", "36%"];

/** Plates of a list: a tile, a name and a time per row. */
export function BoneRows({ rows = 3 }: { rows?: number }) {
  return (
    <div className="bone-rows" aria-hidden="true">
      {Array.from({ length: rows }, (_, i) => (
        <div key={i}>
          <span className="bone tile" />
          <Bone width={WIDTHS[i % WIDTHS.length]} />
          <Bone width="3.5em" />
        </div>
      ))}
    </div>
  );
}

/** A wide plate: a strip, a chart, a grid. */
export function BoneBox({ height }: { height: number }) {
  return <span className="bone box" style={{ height }} aria-hidden="true" />;
}

/**
 * A section whose data is still asked for: its title at once, plates where
 * the data will stand. With an error, the error instead.
 */
export function LoadingCard(props: {
  title: string;
  className: string;
  error?: string | null;
  icon?: ReactNode;
  children: ReactNode;
}) {
  const { title, className, error, icon, children } = props;
  return (
    <section
      className={`card ${className}`}
      aria-label={title}
      aria-busy={!error}
    >
      <h2>
        {icon}
        {title}
      </h2>
      {error ? <p className="error">{error}</p> : children}
    </section>
  );
}

/** A screen before its data: its header, and plates under it. */
export function LoadingScreen(props: {
  title: string;
  error: string | null;
  children?: ReactNode;
}) {
  return (
    <>
      <header className="topbar">
        <div className="topbar-title">
          <h1>{props.title}</h1>
          <div className="topbar-sub">
            <Bone width="9em" />
          </div>
        </div>
      </header>
      {props.error && <p className="error">{props.error}</p>}
      {!props.error && props.children && (
        <div className="loading-screen" aria-busy="true">
          {props.children}
        </div>
      )}
    </>
  );
}
