import { useCallback, useRef, useState } from "react";
import { useDismiss } from "./useDismiss";

/** A small thing opened by a button, closed by a click outside or Escape. */
export function usePopover() {
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLSpanElement>(null);
  const close = useCallback(() => {
    setOpen(false);
  }, []);
  useDismiss(open, box, close);
  const toggle = useCallback(() => {
    setOpen((now) => !now);
  }, []);
  return { open, box, close, toggle };
}
