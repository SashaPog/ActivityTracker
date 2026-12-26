import type { DetailLevel } from "../shell/TopBar";
import { LEVEL_NAMES } from "./blockLevels";
import type { OwnLevel } from "./useBlockLevels";

const CHOICES: (DetailLevel | undefined)[] = ["compact", "detailed", undefined];

/** "⋯ → Always show as …" of a block. */
export function BlockMenu({ title, own }: { title: string; own: OwnLevel }) {
  return (
    <details
      className="block-menu"
      onBlur={(e) => {
        if (!e.currentTarget.contains(e.relatedTarget))
          e.currentTarget.open = false;
      }}
    >
      <summary aria-label={`How ${title} is shown`}>⋯</summary>
      <div role="group" aria-label="Always show as">
        <span className="label">Always show as</span>
        {CHOICES.map((level) => (
          <button
            key={level ?? "switch"}
            type="button"
            aria-pressed={level === own.pinned}
            onClick={(e) => {
              e.currentTarget.closest("details")?.removeAttribute("open");
              own.pin(level);
            }}
          >
            {level
              ? LEVEL_NAMES[level]
              : `Default (${LEVEL_NAMES[own.global]})`}
          </button>
        ))}
      </div>
    </details>
  );
}
