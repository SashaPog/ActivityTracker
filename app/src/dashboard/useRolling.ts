import { useEffect, useState } from "react";
import { isStill } from "../shell/motion";

const ROLL_MS = 350;
/** A smaller step is time going by: it is shown as it is. */
const JUMP_MS = 5000;

/** `target`, reached by quick counting when it jumps (another range). */
export function useRolling(target: number): number {
  const [roll, setRoll] = useState({ from: target, to: target, at: 1 });
  const { from, to, at } = roll;
  const shown = Math.round(from + (to - from) * (1 - (1 - at) ** 3));
  if (to !== target) {
    const jumps = Math.abs(target - to) >= JUMP_MS && !isStill();
    setRoll({ from: shown, to: target, at: jumps ? 0 : 1 });
  }
  const rolling = at < 1;
  useEffect(() => {
    if (!rolling) return;
    const start = performance.now();
    let id = requestAnimationFrame(function step(now) {
      const done = Math.min(1, Math.max(0, now - start) / ROLL_MS);
      setRoll((r) => ({ ...r, at: done }));
      if (done < 1) id = requestAnimationFrame(step);
    });
    return () => {
      cancelAnimationFrame(id);
    };
  }, [rolling, to]);
  return shown;
}
