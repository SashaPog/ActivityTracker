import { moreCount } from "./detail";

/** "Show 20 more" under a list, while some are left out. */
export function ShowMore({
  shown,
  total,
  onMore,
}: {
  shown: number;
  total: number;
  onMore: () => void;
}) {
  const n = moreCount(shown, total);
  if (n === 0) return null;
  return (
    <button type="button" className="show-more" onClick={onMore}>
      Show {n} more{" "}
      <span className="show-more-left">({total - shown} left)</span>
    </button>
  );
}
