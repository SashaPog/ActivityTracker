import { icons } from "./icons";
import { MORE_PAUSES, QUICK_PAUSE_MINUTES } from "./status";

/**
 * The split pause button: the main part pauses {@link QUICK_PAUSE_MINUTES}
 * minutes, the arrow opens the other lengths of the tray (SPEC §9.8).
 */
export function PauseMenu(props: {
  open: boolean;
  onToggle: () => void;
  /** `null` = until resumed. */
  onPause: (minutes: number | null) => void;
}) {
  const { open, onToggle, onPause } = props;
  return (
    <div className="split-button">
      <button
        type="button"
        className="control split-main"
        onClick={() => {
          onPause(QUICK_PAUSE_MINUTES);
        }}
      >
        Pause {QUICK_PAUSE_MINUTES} min
      </button>
      <button
        type="button"
        className="control icon split-more"
        aria-label="More pause lengths"
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={onToggle}
      >
        {icons.more}
      </button>
      {open && (
        <ul className="menu split-menu" role="menu">
          {MORE_PAUSES.map(({ label, minutes }) => (
            <li key={label} role="none">
              <button
                type="button"
                role="menuitem"
                onClick={() => {
                  onPause(minutes);
                }}
              >
                {label}
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
