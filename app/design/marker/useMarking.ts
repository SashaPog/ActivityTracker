import { useEffect, useState } from "react";
import { boxBetween, underBox, whereNow } from "./pick";
import type { Box, Note } from "./notes";

export type Draft = Omit<Note, "id" | "text">;

function draftOf(box: Box): Draft {
  return {
    box,
    where: whereNow(),
    under: underBox(box),
    page: {
      width: window.innerWidth,
      height: window.innerHeight,
      url: location.pathname + location.search,
    },
  };
}

const isOwn = (e: Event) =>
  e.target instanceof Element &&
  e.target.closest(".marker-bar, .marker-panel") !== null;

/**
 * While `on`, a drag draws a rectangle and the page under it gets no mouse
 * events, so open menus and windows stay as they are.
 */
export function useMarking(on: boolean, done: (draft: Draft) => void) {
  const [box, setBox] = useState<Box | null>(null);
  useEffect(() => {
    if (!on) return;
    let from: { x: number; y: number } | null = null;
    const handle = (e: MouseEvent) => {
      if (isOwn(e)) return;
      e.preventDefault();
      e.stopImmediatePropagation();
      const at = { x: e.clientX, y: e.clientY };
      if (e.type === "pointerdown") from = at;
      if (!from) return;
      const drawn = boxBetween(from, at);
      setBox(drawn);
      if (e.type !== "pointerup") return;
      from = null;
      setBox(null);
      if (drawn.width > 4 && drawn.height > 4) done(draftOf(drawn));
    };
    const types = [
      "pointerdown",
      "pointermove",
      "pointerup",
      "mousedown",
      "mouseup",
      "click",
      // Or what the pointer was on would take it for gone and close.
      "pointerover",
      "pointerout",
      "mousemove",
      "mouseover",
      "mouseout",
    ] as const;
    for (const t of types) window.addEventListener(t, handle, true);
    return () => {
      for (const t of types) window.removeEventListener(t, handle, true);
    };
  }, [on, done]);
  return box;
}
