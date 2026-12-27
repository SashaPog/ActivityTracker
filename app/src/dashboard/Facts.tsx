/** A card's main numbers in a row, each under its name. */
export function Facts({ list }: { list: [string, string | number][] }) {
  return (
    <dl className="habit-stats">
      {list.map(([name, value]) => (
        <div key={name}>
          <dt className="label">{name}</dt>
          <dd>{value}</dd>
        </div>
      ))}
    </dl>
  );
}
