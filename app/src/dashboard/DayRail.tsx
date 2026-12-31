import { useCallback, useRef } from "react";
import type { DayStrip, Rail as RailData } from "../api";
import { railQuery, stripsQuery } from "./cardQueries";
import { ListLoading, useCard, useDashboardView } from "./DashboardView";
import { railLayout, type Note, type RailLayout } from "./rail";
import { fitDay, fitSpan } from "./strip";
import { useHeight } from "./useHeight";
import { useLiveSelect } from "./useLive";
import { Empty } from "../shell/Empty";
import { noneWhen } from "./when";

/** Room for the rail before it can be measured. */
const ROOM_PX = 600;
const MINUTE_MS = 60_000;

/** Now, to the minute, on today's rail; `null` on another day. */
function useNowMinute(): number | null {
  const { isToday } = useDashboardView();
  const minute = useLiveSelect(
    useCallback(
      (s) => (isToday && s.live ? Math.floor(s.live.now_ms / MINUTE_MS) : null),
      [isToday],
    ),
  );
  return minute === null ? null : minute * MINUTE_MS;
}

/** Said in place of the rail of a day with nothing recorded. */
function EmptyDay() {
  const { isCurrent } = useDashboardView();
  return (
    <Empty
      title={`Nothing ${noneWhen("day", isCurrent)}.`}
      hint={
        isCurrent
          ? "What you do shows here, from top to bottom."
          : "The PC was off, or the tracker was not running."
      }
    />
  );
}

type Pick = { selected: number | null; onSelect: (start_ms: number) => void };

function Rail(props: Pick & { day: DayStrip; rail: RailData; room: number }) {
  const { day, rail, room, ...pick } = props;
  const nowMs = useNowMinute();
  if (day.bars.length === 0 && rail.stretches.length === 0) return <EmptyDay />;
  const strip = fitDay(day, fitSpan([day]));
  return <Column layout={railLayout({ strip, rail, room, nowMs })} {...pick} />;
}

/**
 * The day as a column: its hours, what each part was, what played beside it,
 * and a note per stretch (SPEC §9.1). A note opens what its stretch held.
 */
export function DayRail(props: Pick) {
  const room = useRef<HTMLDivElement>(null);
  const height = useHeight(room, ROOM_PX);
  const strips = useCard(stripsQuery);
  const rail = useCard(railQuery);
  const day = strips.value?.[0];
  return (
    <div className="rail-room" ref={room}>
      {day && rail.value ? (
        <Rail day={day} rail={rail.value} room={height} {...props} />
      ) : (
        <ListLoading error={rail.error ?? strips.error} rows={8} />
      )}
    </div>
  );
}

function Column({
  layout,
  selected,
  onSelect,
}: {
  layout: RailLayout;
  selected: number | null;
  onSelect: (start_ms: number) => void;
}) {
  const px = (n: number) => `${String(n)}px`;
  return (
    <div className="rail" style={{ height: px(layout.height) }}>
      <div className="rail-hours">
        {layout.hours.map((h) => (
          <span key={h.top} style={{ top: px(h.top) }}>
            {h.label}
          </span>
        ))}
      </div>
      <div className="rail-col">
        {layout.states.map((s) => (
          <i
            key={s.top}
            className={s.state}
            style={{ top: px(s.top), height: px(s.height) }}
          />
        ))}
        {layout.nowTop !== null && (
          <div className="rail-now" style={{ top: px(layout.nowTop) }} />
        )}
      </div>
      <div className="rail-bg">
        {layout.background.map((b) => (
          <i
            key={`${String(b.top)}-${String(b.watched)}`}
            title={`In the background: ${b.watched ? "on screen" : "sound only"}`}
            style={{ top: px(b.top), height: px(b.height) }}
          />
        ))}
      </div>
      <svg className="rail-lines" aria-hidden="true">
        {layout.notes.map((n) => (
          <path key={n.start_ms} d={n.line} />
        ))}
      </svg>
      <div className="rail-notes">
        {layout.notes.map((n) => (
          <RailNote
            key={n.start_ms}
            note={n}
            pressed={n.start_ms === selected}
            onSelect={onSelect}
          />
        ))}
      </div>
    </div>
  );
}

function RailNote({
  note,
  pressed,
  onSelect,
}: {
  note: Note;
  pressed: boolean;
  onSelect: (start_ms: number) => void;
}) {
  return (
    <button
      type="button"
      className="rail-note"
      style={{ top: `${String(note.top)}px` }}
      title={note.times}
      aria-pressed={pressed}
      onClick={() => {
        onSelect(note.start_ms);
      }}
    >
      <b>{note.name}</b>
      <span>{note.duration}</span>
    </button>
  );
}
