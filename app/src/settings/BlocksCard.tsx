import {
  arranged,
  moved,
  sectionsOf,
  type Section,
} from "../dashboard/arrange";
import { MANIFESTS } from "../modules";
import { useModules } from "../shell/ModulesContext";
import { dashboardCards } from "../shell/modules";
import { ResetButton } from "./SettingRow";
import { useSetting } from "./useSetting";
import "./blocks.css";

/** A section with several blocks, named; the others are named by their one. */
const GROUPS: Partial<Record<Section, [string, string?]>> = {
  blocks: ["Sites, games and apps"],
  detail: ["More in Detailed", "Shown only while Detailed is chosen"],
};

interface Item {
  id: string;
  title: string;
}

/** The two arrows of a row. */
function Arrows(props: {
  title: string;
  first: boolean;
  last: boolean;
  onMove: (by: -1 | 1) => void;
}) {
  const { title, first, last, onMove } = props;
  return (
    <span className="settings-order">
      <button
        type="button"
        className="control icon"
        aria-label={`Move ${title} up`}
        disabled={first}
        onClick={() => {
          onMove(-1);
        }}
      >
        ↑
      </button>
      <button
        type="button"
        className="control icon"
        aria-label={`Move ${title} down`}
        disabled={last}
        onClick={() => {
          onMove(1);
        }}
      >
        ↓
      </button>
    </span>
  );
}

type Blocks = NonNullable<ReturnType<typeof useBlocks>>;

/** The stored order and the hidden blocks, and how to change them. */
function useBlocks() {
  const order = useSetting("dashboard.order");
  const hidden = useSetting("dashboard.hidden");
  if (order.value === null || hidden.value === null) return null;
  const ids = order.value;
  const off = hidden.value;
  return {
    ids,
    isOff: (id: string) => off.includes(id),
    show: (id: string, on: boolean) => {
      const others = off.filter((x) => x !== id);
      hidden.set(on ? others : [...others, id]);
    },
    move: (id: string, among: { id: string }[], by: -1 | 1) => {
      order.set(moved(ids, among, id, by));
    },
    onReset:
      order.onReset || hidden.onReset
        ? () => {
            order.onReset?.();
            hidden.onReset?.();
          }
        : undefined,
    error: order.error ?? hidden.error,
  };
}

/** One row: `among` gives it arrows, `card` a switch. */
function BlockRow(props: {
  blocks: Blocks;
  item: Item;
  hint?: string;
  among?: Item[];
  card?: Item;
}) {
  const { blocks, item, hint, among, card } = props;
  const at = among?.findIndex((x) => x.id === item.id);
  return (
    <div
      className="arrange-row"
      data-off={card !== undefined && blocks.isOff(card.id)}
    >
      <span>
        {item.title}
        {hint && <small>{hint}</small>}
      </span>
      {among && (
        <Arrows
          title={item.title}
          first={at === 0}
          last={at === among.length - 1}
          onMove={(by) => {
            blocks.move(item.id, among, by);
          }}
        />
      )}
      {card && (
        <input
          type="checkbox"
          className="switch"
          aria-label={card.title}
          checked={!blocks.isOff(card.id)}
          onChange={(e) => {
            blocks.show(card.id, e.target.checked);
          }}
        />
      )}
    </div>
  );
}

/** A part of the dashboard: one card, or a named group of them. */
interface Part extends Item {
  cards: Item[];
  group?: [string, string?];
}

function PartRows(props: { blocks: Blocks; part: Part; among: Part[] }) {
  const { blocks, part, among } = props;
  const { cards, group } = part;
  if (!group)
    return (
      <BlockRow blocks={blocks} item={part} among={among} card={cards[0]} />
    );
  return (
    <>
      <BlockRow blocks={blocks} item={part} hint={group[1]} among={among} />
      <ol className="arrange">
        {cards.map((c) => (
          <li key={c.id}>
            <BlockRow blocks={blocks} item={c} among={cards} card={c} />
          </li>
        ))}
      </ol>
    </>
  );
}

/** The parts in their order, and the cards beside "Time at the PC". */
function useParts(ids: readonly string[]) {
  const { modules } = useModules();
  const ledger = useSetting("ui.layout").value === "ledger";
  const cardsOf = (section: Section): Item[] =>
    arranged(
      dashboardCards(MANIFESTS, modules, section).filter((c) => !c.off),
      ids,
      ledger ? section : undefined,
    );
  const parts = arranged(sectionsOf(ledger), ids)
    .map(({ id }) => ({ id, cards: cardsOf(id), group: GROUPS[id] }))
    .filter((s) => s.cards.length > 0)
    .map((s): Part => ({ ...s, title: s.group?.[0] ?? s.cards[0].title }));
  return { parts, beside: ledger ? [] : cardsOf("categories") };
}

function BlocksList({ blocks }: { blocks: Blocks }) {
  const { parts, beside } = useParts(blocks.ids);
  return (
    <ol className="arrange">
      <li className="arrange-row fixed">
        <span>
          Time at the PC
          <small>Always first</small>
        </span>
      </li>
      {beside.map((c) => (
        <li key={c.id}>
          <BlockRow
            blocks={blocks}
            item={c}
            hint="Beside the time at the PC"
            card={c}
          />
        </li>
      ))}
      {parts.map((part) => (
        <li key={part.id}>
          <PartRows blocks={blocks} part={part} among={parts} />
        </li>
      ))}
    </ol>
  );
}

/** Settings → Dashboard → Blocks: which are shown, and in which order. */
export function BlocksCard() {
  const blocks = useBlocks();
  if (blocks === null) return null;
  const { onReset, error } = blocks;
  return (
    <section className="card settings-card" aria-label="Blocks">
      <div className="arrange-head">
        <h2>Blocks</h2>
        {onReset && <ResetButton name="the blocks" onReset={onReset} />}
      </div>
      <p className="settings-note">
        A hidden block only leaves the dashboard: its time is still recorded and
        counted.
      </p>
      <BlocksList blocks={blocks} />
      {error && <p className="error">{error}</p>}
    </section>
  );
}
