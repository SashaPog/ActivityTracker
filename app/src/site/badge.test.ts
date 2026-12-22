import { describe, expect, it } from "vitest";
import { siteColor as extSiteColor } from "../../../browser-extension/popupModel.js";
import { SITE_COLORS, siteColor, siteTile } from "./badge";

const DOMAINS = [
  "youtube.com",
  "github.com",
  "google.com",
  "reddit.com",
  "x.com",
  "twitch.tv",
  "wikipedia.org",
  "stackoverflow.com",
  "docs.rs",
  "bbc.co.uk",
  "mail.ru",
  "example.com",
];

describe("site badges (task 4.6.2)", () => {
  it("a domain always gets the same color, in range", () => {
    for (const d of DOMAINS) {
      const c = siteColor(d);
      expect(c).toBe(siteColor(d));
      expect(c).toBeGreaterThanOrEqual(1);
      expect(c).toBeLessThanOrEqual(SITE_COLORS);
    }
  });

  it("different sites spread over the palette", () => {
    expect(new Set(DOMAINS.map(siteColor)).size).toBeGreaterThanOrEqual(6);
  });

  it("the popup's copy picks the same colors", () => {
    for (const d of DOMAINS) expect(extSiteColor(d)).toBe(siteColor(d));
  });

  it("tiles: sites colored, browser pages an icon", () => {
    expect(siteTile("youtube.com")).toEqual({
      kind: "site",
      letter: "Y",
      color: siteColor("youtube.com"),
    });
    expect(siteTile("(browser)")).toEqual({ kind: "browser" });
  });
});
