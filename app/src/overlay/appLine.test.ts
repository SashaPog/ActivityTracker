import { describe, expect, it } from "vitest";
import type { AppLine } from "../api";
import {
  type TextPart,
  appLineParts,
  partsText,
  shortAppName,
  totalParts,
  whoParts,
} from "./appLine";

const SEC = 1000;
const MIN = 60 * SEC;
const text = (parts: TextPart[] | null) =>
  parts ? partsText(parts).replace(/\u00a0/g, " ") : null;

function line(p: Partial<AppLine>): AppLine {
  return {
    label: { type: "app", name: "VS Code" },
    game: false,
    used_ms: 120 * MIN,
    afk_ms: 5 * MIN,
    site: null,
    ...p,
  };
}

const chrome = line({
  label: { type: "app", name: "Google Chrome" },
  used_ms: 8 * MIN + 12 * SEC,
  afk_ms: 0,
  site: { domain: "youtube.com", today_ms: 7 * MIN + 3 * SEC },
});

describe("explicit labels (task 4.7.2)", () => {
  it("total, app and site lines say whose time they are", () => {
    expect(text(totalParts(32 * MIN, 0, false))).toBe(
      "At the PC today · 32 min · AFK 0 s",
    );
    expect(text(totalParts(32 * MIN, null, false))).toBe(
      "At the PC today · 32 min",
    );
    const t = appLineParts(chrome, false);
    expect(text(t.main)).toBe("Chrome · 8 min · AFK 0 s");
    expect(text(t.site)).toBe("youtube.com · 7 min");
  });

  it("games, aliases and private time", () => {
    const game = line({
      label: { type: "app", name: "Aion 2" },
      game: true,
      used_ms: 125 * MIN,
      afk_ms: 3 * MIN,
    });
    expect(text(appLineParts(game, false).main)).toBe(
      "Aion 2 · played 2 h 5 min · AFK 3 min",
    );
    expect(
      text(
        appLineParts(line({ label: { type: "alias", name: "Reading" } }), false)
          .main,
      ),
    ).toBe("Reading · 2 h 0 min · AFK 5 min");
    expect(
      text(appLineParts(line({ label: { type: "private" } }), false).main),
    ).toBe("Private time · 2 h 0 min · AFK 5 min");
  });

  it("short app names drop the vendor only", () => {
    expect(shortAppName("Google Chrome")).toBe("Chrome");
    expect(shortAppName("Microsoft Edge")).toBe("Edge");
    expect(shortAppName("Mozilla Firefox")).toBe("Firefox");
    expect(shortAppName("Google")).toBe("Google");
    expect(shortAppName("Aion 2")).toBe("Aion 2");
    // Aliases keep their name as given.
    expect(text(whoParts({ type: "alias", name: "Google Stuff" }, null))).toBe(
      "Google Stuff",
    );
    expect(
      text(whoParts({ type: "app", name: "Google Chrome" }, "youtube.com")),
    ).toBe("Chrome · youtube.com");
    // The pill (task 4.10.2): the site replaces the browser name.
    const pill = whoParts(
      { type: "app", name: "Google Chrome" },
      "youtube.com",
      true,
    );
    expect(pill).toEqual([{ text: "youtube.com", fit: "site" }]);
    expect(text(whoParts({ type: "app", name: "Notepad" }, null, true))).toBe(
      "Notepad",
    );
  });
});

describe("seconds on and off (task 4.7.2)", () => {
  it("adds seconds to every duration when on", () => {
    const t = appLineParts(chrome, true);
    expect(text(t.main)).toBe("Chrome · 8 min 12 s · AFK 0 s");
    expect(text(t.site)).toBe("youtube.com · 7 min 3 s");
    expect(text(totalParts(32 * MIN + 5 * SEC, 9 * SEC, true))).toBe(
      "At the PC today · 32 min 5 s · AFK 9 s",
    );
  });
});

// Task 4.7.1: long names must never cut the labels or times.
describe("long app and site names", () => {
  const longApp = "Chrome Canary Developer Edition (Profile 3)";
  const longSite = "very-long-subdomain-name-for-testing.example.co.uk";

  it("the header shrinks the app name first, then the site", () => {
    expect(whoParts({ type: "app", name: longApp }, longSite)).toEqual([
      { text: longApp, fit: "name" },
      { text: " · ", fit: "fixed" },
      { text: longSite, fit: "site" },
    ]);
  });

  it("only the name and the domain may shrink; labels and times never", () => {
    const t = appLineParts(
      line({
        label: { type: "app", name: longApp },
        site: { domain: longSite, today_ms: MIN },
      }),
      true,
    );
    expect(t.main.map((p) => p.fit)).toEqual(["name", "fixed"]);
    expect(t.site?.map((p) => p.fit)).toEqual(["site", "fixed"]);
    expect(totalParts(1, 1, true).every((p) => p.fit === "fixed")).toBe(true);
  });
});
