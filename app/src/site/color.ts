/** What has no color of its own: "Uncategorized", Private time. */
const NO_COLOR = "var(--track-strong)";

/**
 * A category's color as it is drawn: the same hue, but in the light theme no
 * brighter than what still shows on white. What the user picked stays stored.
 */
export const drawn = (color: string | null | undefined): string =>
  color ? `oklch(from ${color} min(l, var(--color-l-most)) c h)` : NO_COLOR;
