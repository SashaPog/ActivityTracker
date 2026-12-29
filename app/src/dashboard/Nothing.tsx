/** What stands in place of an empty list: none, or none that a search found. */
export function Nothing({
  search,
  empty = "Nothing in this range.",
  className = "label",
}: {
  search: string;
  empty?: string;
  className?: string;
}) {
  return (
    <p className={className}>{search === "" ? empty : "Nothing found."}</p>
  );
}
