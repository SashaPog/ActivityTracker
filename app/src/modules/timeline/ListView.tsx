import { useState } from "react";
import type { TimelinePiece } from "../../api";
import { ordered, type Order } from "../../shell/order";
import { OrderChoice } from "../../shell/OrderChoice";
import { nameOf, stretches } from "./groups";
import { StretchRows } from "./StretchRows";
import { pieceName } from "../../strip/text";

/** The day as one list, a row for each app or site in turn. */
export function ListView(props: {
  pieces: TimelinePiece[];
  color: (piece: TimelinePiece) => string;
  onPick: (piece: TimelinePiece) => void;
}) {
  const { pieces, color, onPick } = props;
  const [order, setOrder] = useState<Order>("newest");
  const found = stretches(pieces, nameOf("app", pieceName));
  return (
    <section className="card settings-card">
      <div className="list-filters">
        <OrderChoice order={order} onOrder={setOrder} />
      </div>
      <StretchRows
        stretches={ordered(found, order)}
        color={color}
        onPick={onPick}
      />
    </section>
  );
}
