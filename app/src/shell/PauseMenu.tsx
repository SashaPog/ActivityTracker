import { useEffect, useRef, type KeyboardEvent } from "react";
import { icons } from "./icons";
import { MORE_PAUSES, QUICK_PAUSE_MINUTES, menuTarget } from "./status";

/**
 * The menu's keyboard (WAI-ARIA menu button): opening puts the focus on the
 * first item, the arrows, Home and End move it, and closing gives it back to
 * the arrow button unless the user went elsewhere.
 */
function useMenuFocus(open: boolean) {
  const menu = useRef<HTMLUListElement>(null);
  const toggle = useRef<HTMLButtonElement>(null);
  const wasOpen = useRef(false);
  useEffect(() => {
    const items = () => [...(menu.current?.querySelectorAll("button") ?? [])];
    if (open) items()[0]?.focus();
    // Closed with the focus on an item (gone now) or nowhere: back to the arrow.
    else if (wasOpen.current && document.activeElement === document.body) {
      toggle.current?.focus();
    }
    wasOpen.current = open;
  }, [open]);
  const onKeyDown = (e: KeyboardEvent<HTMLUListElement>) => {
    const items = [...e.currentTarget.querySelectorAll("button")];
    const to = menuTarget(
      e.key,
      items.indexOf(document.activeElement as HTMLButtonElement),
      items.length,
    );
    if (to === null) return;
    e.preventDefault();
    items[to]?.focus();
  };
  return { menu, toggle, onKeyDown };
}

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
  const { menu, toggle, onKeyDown } = useMenuFocus(open);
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
        ref={toggle}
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
        <ul
          ref={menu}
          className="menu split-menu"
          role="menu"
          onKeyDown={onKeyDown}
        >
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
