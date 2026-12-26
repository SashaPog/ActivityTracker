import { delta, deltaTone } from "./delta";

/** The change against the week before, colored by whether it is welcome. */
export function Change(props: {
  ms: number;
  before: number;
  lessIsBetter?: boolean;
}) {
  const { ms, before, lessIsBetter } = props;
  return (
    <span className={`report-delta ${deltaTone(ms, before, lessIsBetter)}`}>
      {delta(ms, before)}
    </span>
  );
}
