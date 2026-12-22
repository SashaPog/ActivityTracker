import type { OverlaySettings, OverlayStatus } from "../../api";
import { SliderField } from "../../settings/SliderField";
import { SwitchRow } from "../../settings/SwitchRow";
import { HotkeyField } from "./HotkeyField";
import { SessionRule } from "./SessionRule";

/** Settings → Overlay → Showing: when and how the panels are shown. */
export function ShowingCard(props: {
  status: OverlayStatus;
  save: (next: OverlaySettings) => void;
}) {
  const { status, save } = props;
  const s = status.settings;
  return (
    <section className="card settings-card" aria-label="Showing">
      <h2>Showing</h2>
      <SwitchRow
        label="Shown now"
        hint="The hotkey toggles this too."
        checked={s.visible}
        onChange={(visible) => {
          save({ ...s, visible });
        }}
      />
      <HotkeyField
        hotkey={s.hotkey}
        error={status.hotkey_error}
        onChange={(hotkey) => {
          save({ ...s, hotkey });
        }}
      />
      <SwitchRow
        label="Only show over games"
        hint="Hides the overlay while a non-game app is in front."
        checked={s.auto_hide === "games"}
        onChange={(on) => {
          save({ ...s, auto_hide: on ? "games" : "off" });
        }}
      />
      <SessionRule s={s} save={save} />
      <SwitchRow
        label="Show seconds"
        hint={'Times tick every second ("8 min 12 s"). Off: whole minutes.'}
        checked={s.show_seconds}
        onChange={(show_seconds) => {
          save({ ...s, show_seconds });
        }}
      />
      <SliderField
        label="Opacity"
        hint="Fades the panels, never the text."
        value={s.opacity}
        min={30}
        max={100}
        step={5}
        format={(v) => `${String(v)}%`}
        onCommit={(opacity) => {
          save({ ...s, opacity });
        }}
      />
    </section>
  );
}
