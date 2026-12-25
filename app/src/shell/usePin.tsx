import { useEffect, useState } from "react";
import { pinStatus, pinTouch } from "../api";
import { PinPrompt } from "./PinPrompt";
import type { DetailLevel } from "./TopBar";

/** How often the use of the app is reported, at most. */
const TOUCH_EVERY_MS = 30_000;

/** Clicks and keys keep an unlocked session open (SPEC §6.5). */
export function useKeepUnlocked() {
  useEffect(() => {
    let last = 0;
    const touch = () => {
      if (Date.now() - last < TOUCH_EVERY_MS) return;
      last = Date.now();
      void pinTouch().catch(() => undefined);
    };
    window.addEventListener("pointerdown", touch);
    window.addEventListener("keydown", touch);
    return () => {
      window.removeEventListener("pointerdown", touch);
      window.removeEventListener("keydown", touch);
    };
  }, []);
}

/**
 * The detail level, which asks for the PIN before "Detailed" when that is
 * set. `prompt` is the question while it is open.
 */
export function useDetailLevel() {
  const [level, setLevel] = useState<DetailLevel>("compact");
  const [asking, setAsking] = useState(false);
  const choose = (next: DetailLevel) => {
    if (next !== "detailed") {
      setLevel(next);
      return;
    }
    pinStatus().then(
      (s) => {
        if (s.detailed_requires_pin && !s.unlocked) setAsking(true);
        else setLevel(next);
      },
      // Rust refuses the details itself.
      () => {
        setLevel(next);
      },
    );
  };
  const prompt = asking && (
    <PinPrompt
      reason="Window titles and pages are behind your PIN."
      onUnlocked={() => {
        setAsking(false);
        setLevel("detailed");
      }}
      onClose={() => {
        setAsking(false);
      }}
    />
  );
  return { level, choose, prompt };
}
