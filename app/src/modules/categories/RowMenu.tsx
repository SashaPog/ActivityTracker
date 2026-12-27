import { IconButton } from "../../shell/IconButton";
import { icons } from "../../shell/icons";
import { usePopover } from "../../shell/usePopover";

/** "⋯" at the end of a row, with what can be done with it. */
export function RowMenu(props: {
  label: string;
  items: readonly (readonly [string, () => void])[];
}) {
  const { label, items } = props;
  const { open, box, close, toggle } = usePopover();
  return (
    <span className="cats-menu" ref={box}>
      <IconButton label={label} icon={icons.dots} onClick={toggle} />
      {open && (
        <span className="cats-menu-list">
          {items.map(([name, run]) => (
            <button
              key={name}
              type="button"
              className="control"
              onClick={() => {
                close();
                run();
              }}
            >
              {name}
            </button>
          ))}
        </span>
      )}
    </span>
  );
}
