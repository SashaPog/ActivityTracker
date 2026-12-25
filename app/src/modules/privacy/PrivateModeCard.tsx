import { useState } from "react";
import { privateModeGet, privateModeSet, toApiError } from "../../api";
import { usePage } from "../../settings/pageState";
import { SwitchRow } from "../../settings/SwitchRow";
import { PinPrompt } from "../../shell/PinPrompt";

/** The tray can switch it too: the card asks again this often. */
const CHECK_MS = 5_000;

/** "Everything now = Private time" (SPEC §6.6). */
export function PrivateModeCard() {
  const { value, setValue, error, reload } = usePage(privateModeGet, {
    refreshMs: CHECK_MS,
  });
  const [asking, setAsking] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  const set = (on: boolean) => {
    setFailed(null);
    privateModeSet(on).then(
      () => {
        setValue(on);
      },
      (e: unknown) => {
        const { code, message } = toApiError(e);
        if (code === "pin_required") setAsking(true);
        else setFailed(message);
        reload();
      },
    );
  };
  const shown = failed ?? error;
  return (
    <section className="card settings-card" aria-label="Private mode">
      <h2>Private mode</h2>
      <SwitchRow
        label="Private mode is on"
        hint="Everything from now on is recorded as “Private time” only, also what plays in the background."
        checked={value === true}
        onChange={set}
      />
      {shown && <p className="error">{shown}</p>}
      {asking && (
        <PinPrompt
          reason="Turning private mode off needs your PIN."
          onUnlocked={() => {
            setAsking(false);
            set(false);
          }}
          onClose={() => {
            setAsking(false);
          }}
        />
      )}
    </section>
  );
}
