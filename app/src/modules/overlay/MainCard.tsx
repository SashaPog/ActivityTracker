import type { OverlaySettings, OverlayStatus } from "../../api";
import { SliderField } from "../../settings/SliderField";
import { SwitchRow } from "../../settings/SwitchRow";
import { HotkeyField } from "./HotkeyField";
import { LayoutRows } from "./LayoutRows";
import { resetOf } from "./resetOf";

interface Props {
  status: OverlayStatus;
  save: (next: OverlaySettings) => void;
  onMove: () => void;
}

/** When and how the panels are shown, while the overlay is on. */
function ShownRows({ status, save, onMove }: Props) {
  const s = status.settings;
  return (
    <>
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
        onReset={resetOf(status, "hotkey", save)}
        onChange={(hotkey) => {
          save({ ...s, hotkey });
        }}
      />
      <LayoutRows status={status} save={save} onMove={onMove} />
      <SliderField
        label="Opacity"
        hint="Fades the panels, never the text."
        value={s.opacity}
        limits={[30, 100]}
        step={5}
        onReset={resetOf(status, "opacity", save)}
        format={(v) => `${String(v)} %`}
        onCommit={(opacity) => {
          save({ ...s, opacity });
        }}
      />
      <SwitchRow
        label="Only show over games"
        hint="Hides the overlay while a non-game app is in front."
        checked={s.auto_hide === "games"}
        onReset={resetOf(status, "auto_hide", save)}
        onChange={(on) => {
          save({ ...s, auto_hide: on ? "games" : "off" });
        }}
      />
      <SwitchRow
        label="Show seconds"
        hint={'Times tick every second ("8 min 12 s"). Off: whole minutes.'}
        checked={s.show_seconds}
        onReset={resetOf(status, "show_seconds", save)}
        onChange={(show_seconds) => {
          save({ ...s, show_seconds });
        }}
      />
    </>
  );
}

/** Settings → Overlay → the main card: the switch and what goes with it. */
export function MainCard(props: Props & { error: string | null }) {
  const { status, save, error } = props;
  const s = status.settings;
  return (
    <section className="card settings-card" aria-label="Overlay">
      <h2>Overlay</h2>
      <SwitchRow
        label="Show the overlay"
        hint="Small always-on-top panels over any window. Clicks go through them and they never take focus. Works over windowed and borderless games; exclusive fullscreen is not supported, so switch those games to borderless. Off: no hotkey is registered."
        checked={s.enabled}
        onChange={(enabled) => {
          save({ ...s, enabled });
        }}
      />
      {s.enabled && <ShownRows {...props} />}
      {error && <p className="error">{error}</p>}
    </section>
  );
}
