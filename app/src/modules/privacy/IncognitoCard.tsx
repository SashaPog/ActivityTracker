import { settingsGet, settingsSet, type Settings } from "../../api";
import { usePage } from "../../settings/pageState";

type Mode = Settings["privacy.incognito"];

const MODES: readonly (readonly [Mode, string, string])[] = [
  [
    "time_only",
    "Time only",
    "Counted as “Private browsing”: no site, title or address.",
  ],
  ["not_tracked", "Not tracked", "Nothing is recorded; the time is a gap."],
];

export function IncognitoCard() {
  const { value, setValue, error, save } = usePage(settingsGet);
  const choose = (mode: Mode) => {
    save(settingsSet({ "privacy.incognito": mode }), () => {
      setValue((s) => s && { ...s, "privacy.incognito": mode });
    });
  };
  return (
    <section className="card settings-card" aria-label="Incognito windows">
      <h2>Incognito windows</h2>
      <div className="privacy-modes">
        {MODES.map(([mode, label, hint]) => (
          <label className="framed privacy-mode" key={mode}>
            <input
              type="radio"
              name="incognito"
              checked={value?.["privacy.incognito"] === mode}
              onChange={() => {
                choose(mode);
              }}
            />
            <span>
              <span className="settings-label">{label}</span>
              <span className="settings-hint">{hint}</span>
            </span>
          </label>
        ))}
      </div>
      {error && <p className="error">{error}</p>}
    </section>
  );
}
