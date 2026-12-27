import { describe, expect, it } from "vitest";
import type { CountKind, CountSeen } from "../../api";
import { sameEntry, seenGroups, seenText } from "./text";

const seen = (id: number, kind: CountKind): CountSeen => ({
  entry: { id, kind, name: kind },
  how: "video",
  ms: 5 * 60_000,
});

describe("seenGroups", () => {
  it("splits into apps, sites and games, without the empty ones", () => {
    const groups = seenGroups([seen(1, "site"), seen(2, "app")]);
    expect(groups.map(([title]) => title)).toEqual(["Apps", "Sites"]);
    expect(seenText(seen(1, "site"))).toBe("Video · 5\u00a0min");
  });
});

describe("sameEntry", () => {
  it("tells a site from an app with the same id, a game being an app", () => {
    const app = seen(1, "app").entry;
    expect(sameEntry(app, seen(1, "game").entry)).toBe(true);
    expect(sameEntry(app, seen(1, "site").entry)).toBe(false);
  });
});
