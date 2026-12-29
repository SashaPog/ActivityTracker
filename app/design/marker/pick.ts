import { last } from "../data/list";
import type { Box } from "./notes";

export function boxBetween(
  a: { x: number; y: number },
  b: { x: number; y: number },
): Box {
  return {
    x: Math.min(a.x, b.x),
    y: Math.min(a.y, b.y),
    width: Math.abs(a.x - b.x),
    height: Math.abs(a.y - b.y),
  };
}

function inside(element: Element, box: Box): boolean {
  const r = element.getBoundingClientRect();
  const x = r.left + r.width / 2;
  const y = r.top + r.height / 2;
  return (
    r.width > 0 &&
    x >= box.x &&
    x <= box.x + box.width &&
    y >= box.y &&
    y <= box.y + box.height
  );
}

function describe(element: Element): string {
  const names = [...element.classList].map((c) => `.${c}`).join("");
  const text = element.textContent.trim().replace(/\s+/g, " ").slice(0, 60);
  return `${element.tagName.toLowerCase()}${names} "${text}"`;
}

const OWN = "[data-marker]";

/** The outermost elements whose middle is in the box. */
export function underBox(box: Box): string[] {
  const all = [...document.body.querySelectorAll("*")].filter(
    (e) => !e.closest(OWN) && inside(e, box),
  );
  const outer = all.filter((e) => !all.includes(e.parentElement as Element));
  return outer.slice(0, 12).map(describe);
}

/** The window or screen the mark is on, by its headings. */
export function whereNow(): string {
  const dialog = last([...document.querySelectorAll("dialog[open]")]);
  const screen = document.querySelector('nav [aria-current="page"]');
  const heading = (dialog ?? document).querySelector("h1, h2, h3");
  const parts = [
    screen?.textContent,
    dialog ? "window" : "",
    heading?.textContent,
  ];
  return parts.filter(Boolean).join(" / ");
}
