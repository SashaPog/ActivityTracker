import { useCallback } from "react";
import { pinStatus, privacyGet } from "../../api";
import { usePage } from "../../settings/pageState";

/** How often the screen asks whether it is still unlocked. */
const LOCK_CHECK_MS = 5_000;

/** The rules and the state of the PIN; `reload` after a change. */
export function usePrivacy() {
  const pin = usePage(pinStatus, { refreshMs: LOCK_CHECK_MS });
  const page = usePage(privacyGet, { reloadOn: pin.value?.unlocked });
  const { reload: reloadPin } = pin;
  const { reload: reloadPage } = page;
  const reload = useCallback(() => {
    reloadPin();
    reloadPage();
  }, [reloadPin, reloadPage]);
  return {
    pin: pin.value,
    page: page.value,
    error: pin.error ?? page.error,
    reload,
  };
}
