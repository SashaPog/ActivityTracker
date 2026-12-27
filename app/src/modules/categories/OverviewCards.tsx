import type { CategoriesOverview, CategoriesPage } from "../../api";
import { formatDuration, percentShares } from "../../format";
import { cards, groups, topNames, type Card, type CardKey } from "./overview";

function CardButton(props: {
  card: Card;
  share: number;
  top: string;
  chosen: boolean;
  onChoose: (key: CardKey) => void;
}) {
  const { card, share, top, chosen, onChoose } = props;
  return (
    <button
      type="button"
      className="cats-card framed"
      aria-pressed={chosen}
      onClick={() => {
        onChoose(card.key);
      }}
    >
      <span className="cats-row">
        <i
          className="cats-swatch"
          style={{ background: card.color ?? "var(--track-strong)" }}
        />
        <span className="cats-name" title={card.name}>
          {card.name}
        </span>
        <span className="settings-hint">{share} %</span>
      </span>
      <b>{formatDuration(card.ms)}</b>
      <span className="cats-share-line" aria-hidden="true">
        <i
          style={{
            width: `${String(share)}%`,
            background: card.color ?? "var(--track-strong)",
          }}
        />
      </span>
      <span className="settings-hint">{top || "Nothing in this period"}</span>
    </button>
  );
}

export function OverviewCards(props: {
  page: CategoriesPage;
  overview: CategoriesOverview;
  chosen: CardKey | undefined;
  onChoose: (key: CardKey) => void;
}) {
  const { page, overview, chosen, onChoose } = props;
  const all = cards(page, overview);
  const shares = percentShares(all.map((c) => c.ms));
  return (
    <div className="cats-cards">
      {all.map((card, i) => (
        <CardButton
          key={card.key}
          card={card}
          share={shares[i] ?? 0}
          top={topNames(groups(page, overview, card.key), 3).join(", ")}
          chosen={card.key === chosen}
          onChoose={onChoose}
        />
      ))}
    </div>
  );
}
