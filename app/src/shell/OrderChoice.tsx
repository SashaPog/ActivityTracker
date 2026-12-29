import { Choice } from "./ListTools";
import { LENGTH_ORDERS, ORDERS, type Order } from "./order";

/** Sums by source go by length only (`timed` false): they have no time of day. */
export function OrderChoice(props: {
  order: Order;
  onOrder: (order: Order) => void;
  timed?: boolean;
}) {
  const { order, onOrder, timed = true } = props;
  return (
    <Choice
      label="Order"
      value={order}
      options={timed ? ORDERS : LENGTH_ORDERS}
      onChange={(v) => {
        onOrder(v as Order);
      }}
    />
  );
}
