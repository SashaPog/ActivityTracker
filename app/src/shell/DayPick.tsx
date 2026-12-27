import { useCallback, useRef, useState } from "react";
import type { DayKey } from "../api";
import type { RangeKind } from "../range";
import { Calendar } from "./Calendar";
import type { HeaderRange } from "./header";
import { icons } from "./icons";
import { useDismiss } from "./useDismiss";

/** The date under the header's title, which opens a calendar (SPEC §9.1). */
export function DayPick(props: {
  range: HeaderRange;
  onPick: (day: DayKey, kind: RangeKind) => void;
  label: string;
  daysOnly?: boolean;
}) {
  const { range, onPick, label, daysOnly } = props;
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLSpanElement>(null);
  const close = useCallback(() => {
    setOpen(false);
  }, []);
  useDismiss(open, box, close);
  return (
    <span className="day-pick" ref={box}>
      <button
        type="button"
        className="day-pick-button"
        aria-label={`${label}, open the calendar`}
        aria-haspopup="dialog"
        aria-expanded={open}
        onClick={() => {
          setOpen((o) => !o);
        }}
      >
        {icons.calendar}
        {label}
      </button>
      {open && (
        <Calendar
          day={range.day}
          kind={range.kind}
          today={range.today}
          daysOnly={daysOnly}
          onPick={(day, kind) => {
            close();
            onPick(day, kind);
          }}
        />
      )}
    </span>
  );
}
