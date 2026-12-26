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
 * Asks for the PIN before something that shows details, when that is set.
 * `prompt` is the question while it is open.
 */
export function useDetailGate() {
  const [waiting, setWaiting] = useState<{ then: () => void } | null>(null);
  const gate = (then: () => void) => {
    pinStatus().then(
      (s) => {
        if (s.detailed_requires_pin && !s.unlocked) setWaiting({ then });
        else then();
      },
      // Rust refuses the details itself.
      then,
    );
  };
  const prompt = waiting && (
    <PinPrompt
      reason="Window titles and pages are behind your PIN."
      onUnlocked={() => {
        setWaiting(null);
        waiting.then();
      }}
      onClose={() => {
        setWaiting(null);
      }}
    />
  );
  return { gate, prompt };
}

/** The detail level of the dashboard's switch. */
export function useDetailLevel() {
  const [level, setLevel] = useState<DetailLevel>("compact");
  const { gate, prompt } = useDetailGate();
  const choose = (next: DetailLevel) => {
    if (next === "detailed") {
      gate(() => {
        setLevel(next);
      });
    } else setLevel(next);
  };
  return { level, choose, prompt };
}
