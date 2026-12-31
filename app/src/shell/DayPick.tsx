import type { DayKey } from "../api";
import type { RangeKind } from "../range";
import { ownDays } from "../range";
import { Calendar } from "./Calendar";
import { OwnCalendar } from "./OwnCalendar";
import type { HeaderRange } from "./header";
import { icons } from "./icons";
import { usePopover } from "./usePopover";

/** The date under the header's title, which opens a calendar (SPEC §9.1). */
export function DayPick(props: {
  range: HeaderRange;
  onPick: (day: DayKey, kind: RangeKind) => void;
  label: string;
  daysOnly?: boolean;
}) {
  const { range, onPick, label, daysOnly } = props;
  const { open, box, close, toggle } = usePopover();
  const Shown = ownDays(range.kind) === null ? Calendar : OwnCalendar;
  return (
    <span className="day-pick" ref={box}>
      <button
        type="button"
        className="day-pick-button"
        aria-label={`${label}, open the calendar`}
        aria-haspopup="dialog"
        aria-expanded={open}
        onClick={toggle}
      >
        {icons.calendar}
        {label}
      </button>
      {open && (
        <Shown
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
