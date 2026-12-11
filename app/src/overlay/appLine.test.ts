import { describe, expect, it } from "vitest";
import type { AppLine } from "../api";
import { type TextPart, appLineParts, partsText, whoParts } from "./appLine";

const MIN = 60_000;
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

describe("appLineParts", () => {
  it("app, game, browser, alias and private", () => {
    const app = appLineParts(line({}), true);
    expect(text(app.main)).toBe("VS Code · today 2 h 0 min · AFK 5 min");
    expect(app.site).toBeNull();
    expect(
      text(
        appLineParts(
          line({ label: { type: "app", name: "Space Game" }, game: true }),
          true,
        ).main,
      ),
    ).toBe("Space Game · played 2 h 0 min · AFK 5 min");
    expect(
      text(
        appLineParts(
          line({
            label: { type: "app", name: "Google Chrome" },
            site: { domain: "youtube.com", today_ms: 46 * MIN },
          }),
          true,
        ).site,
      ),
    ).toBe("youtube.com · today 46 min");
    expect(
      text(
        appLineParts(line({ label: { type: "alias", name: "Reading" } }), true)
          .main,
      ),
    ).toBe("Reading · today 2 h 0 min · AFK 5 min");
    expect(
      text(appLineParts(line({ label: { type: "private" } }), true).main),
    ).toBe("Private time · today 2 h 0 min · AFK 5 min");
  });
});

// Task 4.7.1: long names must never cut the times or the site.
describe("long app and site names", () => {
  const longApp = "Google Chrome Canary Developer Edition (Profile 3)";
  const longSite = "very-long-subdomain-name-for-testing.example.co.uk";
  const browser = line({
    label: { type: "app", name: longApp },
    used_ms: MIN,
    afk_ms: 3_000,
    site: { domain: longSite, today_ms: 46 * MIN },
  });

  it("the header shrinks the app name first, then the site", () => {
    expect(whoParts({ type: "app", name: longApp }, longSite)).toEqual([
      { text: longApp, fit: "name" },
      { text: " · ", fit: "fixed" },
      { text: longSite, fit: "site" },
    ]);
    expect(whoParts({ type: "app", name: longApp }, null)).toEqual([
      { text: longApp, fit: "name" },
    ]);
  });

  it("a browser's app-today line drops the name the header shows", () => {
    const t = appLineParts(browser, true);
    expect(t.main.every((p) => p.fit === "fixed")).toBe(true);
    expect(text(t.main)).toBe("Today 1 min · AFK 3 s");
    // The site line: the domain may shrink, its time never.
    expect(t.site?.map((p) => p.fit)).toEqual(["site", "fixed"]);
    expect(text(t.site)).toBe(`${longSite} · today 46 min`);
  });

  it("without the header the name stays, as the part that shrinks", () => {
    const t = appLineParts(browser, false);
    expect(t.main.map((p) => p.fit)).toEqual(["name", "fixed", "fixed"]);
    expect(t.main[0].text).toBe(longApp);
    expect(text(t.main.slice(1))).toBe(" · today 1 min · AFK 3 s");
  });
});
