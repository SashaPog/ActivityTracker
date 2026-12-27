import { useRef } from "react";
import type { DayKey } from "../api";
import type { HeaderRange } from "./header";
import { icons } from "./icons";

/**
 * The date under the header's title, which opens a calendar to pick a day (SPEC §9.1). With a
 * week or a month shown it is plain text.
 */
export function DayPick(props: {
  range: HeaderRange;
  onDay: (day: DayKey) => void;
  label: string;
}) {
  const { range, onDay, label } = props;
  const input = useRef<HTMLInputElement>(null);
  if (range.kind !== "day") return label;
  return (
    <span className="day-pick">
      <button
        type="button"
        className="day-pick-button"
        aria-label={`${label}, open the calendar`}
        onClick={() => {
          // jsdom has no showPicker.
          const calendar = input.current;
          if (calendar && "showPicker" in calendar) calendar.showPicker();
        }}
      >
        {icons.calendar}
        {label}
      </button>
      <input
        ref={input}
        type="date"
        tabIndex={-1}
        aria-label="Pick a day"
        value={range.day}
        max={range.today ?? undefined}
        onChange={(e) => {
          // Empty while the date is being typed or was cleared.
          if (e.target.value !== "") onDay(e.target.value);
        }}
      />
    </span>
  );
}
