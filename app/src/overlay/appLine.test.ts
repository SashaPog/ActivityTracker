import { describe, expect, it } from "vitest";
import type { AppLine } from "../api";
import { appLineText } from "./appLine";

const MIN = 60_000;
const plain = (t: { main: string; site: string | null }) => ({
  main: t.main.replace(/\u00a0/g, " "),
  site: t.site?.replace(/\u00a0/g, " ") ?? null,
});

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

describe("appLineText", () => {
  it("app, game, browser, alias and private", () => {
    expect(plain(appLineText(line({})))).toEqual({
      main: "VS Code · today 2 h 0 min · AFK 5 min",
      site: null,
    });
    expect(
      plain(
        appLineText(
          line({ label: { type: "app", name: "Space Game" }, game: true }),
        ),
      ).main,
    ).toBe("Space Game · played 2 h 0 min · AFK 5 min");
    expect(
      plain(
        appLineText(
          line({
            label: { type: "app", name: "Google Chrome" },
            site: { domain: "youtube.com", today_ms: 46 * MIN },
          }),
        ),
      ).site,
    ).toBe("youtube.com · today 46 min");
    expect(
      plain(appLineText(line({ label: { type: "alias", name: "Reading" } })))
        .main,
    ).toBe("Reading · today 2 h 0 min · AFK 5 min");
    expect(plain(appLineText(line({ label: { type: "private" } }))).main).toBe(
      "Private time · today 2 h 0 min · AFK 5 min",
    );
  });
});
