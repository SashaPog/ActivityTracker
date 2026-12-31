/** Line icons (24 × 24, stroke = currentColor) from the design mockups. */

import type { ReactNode } from "react";

function Icon({ size = 18, children }: { size?: number; children: ReactNode }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      aria-hidden="true"
    >
      {children}
    </svg>
  );
}

export const icons = {
  switches: (
    <Icon size={18}>
      <path d="M4 8h14l-4-4M20 16H6l4 4" />
    </Icon>
  ),
  focus: (
    <Icon size={20}>
      <circle cx="12" cy="12" r="9" />
      <circle cx="12" cy="12" r="4" />
    </Icon>
  ),
  flame: (
    <Icon size={20}>
      <path d="M12 3s6 5 6 11a6 6 0 0 1-12 0c0-2 1-4 2-5 0 2 1 3 2 3 0-4 2-9 2-9z" />
    </Icon>
  ),
  calendar: (
    <Icon size={14}>
      <rect x="3" y="5" width="18" height="16" rx="2" />
      <path d="M3 10h18M8 3v4M16 3v4" />
    </Icon>
  ),
  watch: (
    <Icon size={15}>
      <path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z" />
      <circle cx="12" cy="12" r="3" />
    </Icon>
  ),
  listen: (
    <Icon size={15}>
      <path d="M9 18V5l12-2v13" />
      <circle cx="6" cy="18" r="3" />
      <circle cx="18" cy="16" r="3" />
    </Icon>
  ),
  dashboard: (
    <Icon>
      <rect x="3" y="3" width="7" height="9" rx="1.5" />
      <rect x="14" y="3" width="7" height="5" rx="1.5" />
      <rect x="14" y="12" width="7" height="9" rx="1.5" />
      <rect x="3" y="16" width="7" height="5" rx="1.5" />
    </Icon>
  ),
  timeline: (
    <Icon>
      <path d="M3 6h10M3 12h16M3 18h7" />
    </Icon>
  ),
  reports: (
    <Icon>
      <path d="M7 3h7l5 5v13H7z" />
      <path d="M10 13h6M10 17h6" />
    </Icon>
  ),
  categories: (
    <Icon>
      <path d="M3 12V4h8l10 10-8 8z" />
      <circle cx="7.5" cy="8.5" r="1.5" />
    </Icon>
  ),
  privacy: (
    <Icon>
      <rect x="5" y="11" width="14" height="10" rx="2" />
      <path d="M8 11V8a4 4 0 0 1 8 0v3" />
    </Icon>
  ),
  settings: (
    <Icon>
      <circle cx="12" cy="12" r="3" />
      <path d="M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M4.9 19.1 7 17M17 7l2.1-2.1" />
    </Icon>
  ),
  browser: (
    <Icon>
      <circle cx="12" cy="12" r="9" />
      <path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18" />
    </Icon>
  ),
  games: (
    <Icon>
      <rect x="2" y="7" width="20" height="11" rx="5" />
      <path d="M7 11v3M5.5 12.5h3" />
      <circle cx="16" cy="11.5" r="1" />
      <circle cx="18" cy="13.5" r="1" />
    </Icon>
  ),
  apps: (
    <Icon>
      <rect x="3" y="4" width="18" height="14" rx="2" />
      <path d="M8 21h8" />
    </Icon>
  ),
  plus: (
    <Icon size={15}>
      <path d="M12 5v14M5 12h14" />
    </Icon>
  ),
  edit: (
    <Icon size={15}>
      <path d="M4 20h4L19 9l-4-4L4 16zM14 6l4 4" />
    </Icon>
  ),
  trash: (
    <Icon size={15}>
      <path d="M5 7h14M10 7V4h4v3M7 7l1 13h8l1-13" />
    </Icon>
  ),
  drag: (
    <Icon size={14}>
      <path
        d="M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01"
        strokeLinecap="round"
        strokeWidth="3"
      />
    </Icon>
  ),
  dots: (
    <Icon size={16}>
      <path
        d="M5 12h.01M12 12h.01M19 12h.01"
        strokeLinecap="round"
        strokeWidth="3"
      />
    </Icon>
  ),
  shield: (
    <Icon size={16}>
      <path d="M12 3l8 3v6c0 5-4 8-8 9-4-1-8-4-8-9V6z" />
    </Icon>
  ),
  prev: (
    <Icon size={16}>
      <path d="M15 5l-7 7 7 7" />
    </Icon>
  ),
  next: (
    <Icon size={16}>
      <path d="M9 5l7 7-7 7" />
    </Icon>
  ),
  more: (
    <Icon size={14}>
      <path d="M6 9l6 6 6-6" />
    </Icon>
  ),
};

/** The app mark: a ring with an accent arc. */
export function Logo() {
  return (
    <svg
      width="26"
      height="26"
      viewBox="0 0 26 26"
      fill="none"
      strokeWidth="5"
      aria-hidden="true"
    >
      <path
        d="M14.05 3.05A10 10 0 1 1 10.24 22.61"
        stroke="var(--state-active)"
      />
      <path
        d="M8.31 21.83A10 10 0 0 1 3.22 10.92"
        stroke="var(--state-passive)"
      />
      <path d="M3.86 8.93A10 10 0 0 1 11.95 3.05" stroke="var(--state-afk)" />
    </svg>
  );
}
