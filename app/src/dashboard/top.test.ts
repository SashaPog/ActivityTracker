import { describe, expect, it } from "vitest";
import type { Top, TopEntry, TopKey } from "../api";
import { siteColor } from "../site/badge";
import { searched, topRows } from "./top";

const MIN = 60_000;

/** What Rust makes of a key (`TopKey::id`); fixtures only. */
function rowId(key: TopKey): string {
  switch (key.type) {
    case "app":
    case "alias":
      return `${key.type}:${String(key.id)}`;
    case "site":
      return `site:${key.domain}`;
    default:
      return key.type;
  }
}

function entry(
  key: TopKey,
  used: number,
  name: string | null = null,
): TopEntry {
  return {
    id: rowId(key),
    key,
    name,
    exe_name: null,
    active_ms: used,
    passive_ms: 0,
    afk_ms: 0,
    used_ms: used,
  };
}

function top(entries: TopEntry[], total = entries.length): Top {
  return { range: { from_ms: 0, to_ms: 1 }, entries, total };
}

describe("topRows", () => {
  it("scales bars to the largest and counts the rest", () => {
    const t = top(
      [
        entry({ type: "site", domain: "youtube.com" }, 46 * MIN),
        entry({ type: "site", domain: "github.com" }, 14 * MIN),
        entry({ type: "no_site" }, 8 * MIN),
        entry({ type: "private" }, 4 * MIN),
        entry({ type: "site", domain: "(browser)" }, 10),
      ],
      10,
    );
    const { rows, more } = topRows(t, 4);
    expect(rows.map((r) => [r.label, r.letter, r.pct])).toEqual([
      ["youtube.com", "Y", 100],
      ["github.com", "G", 30],
      ["No site data", "N", 17],
      ["Private time", "P", 9],
    ]);
    expect(more).toBe(6);
  });

  it("labels browser pages and aliases, keeps tiny bars visible", () => {
    const { rows } = topRows(
      top([
        entry({ type: "alias", id: 3 }, 60 * MIN, "Reading"),
        entry({ type: "site", domain: "(browser)" }, 1000),
      ]),
      4,
    );
    expect(rows.map((r) => [r.id, r.label, r.letter, r.pct])).toEqual([
      ["alias:3", "Reading", "R", 100],
      ["site:(browser)", "Browser pages", "B", 2],
    ]);
  });

  it("badges: site colors, icons for Private time and Browser pages (task 4.6.2)", () => {
    const { rows } = topRows(
      top([
        entry({ type: "site", domain: "youtube.com" }, 4 * MIN),
        entry({ type: "private" }, 3 * MIN),
        entry({ type: "site", domain: "(browser)" }, 2 * MIN),
        entry({ type: "no_site" }, MIN),
        entry({ type: "app", id: 1 }, MIN, "VS Code"),
      ]),
      10,
    );
    expect(rows.map((r) => r.tile)).toEqual([
      { kind: "site", letter: "Y", color: siteColor("youtube.com") },
      { kind: "private" },
      { kind: "browser" },
      { kind: "letter", letter: "N", color: expect.any(Number) as number },
      { kind: "letter", letter: "V", color: expect.any(Number) as number },
    ]);
  });

  it("is empty without data", () => {
    expect(topRows(null, 4)).toEqual({ rows: [], more: 0 });
    expect(topRows(top([]), 4)).toEqual({ rows: [], more: 0 });
  });
});

describe("searched", () => {
  const list = top(
    [
      entry({ type: "site", domain: "example.com" }, 3),
      entry({ type: "site", domain: "reddit.com" }, 2),
    ],
    9,
  );

  it("keeps the entries a search finds and counts only them", () => {
    const found = searched(list, "REDD");
    expect(found.entries).toEqual([list.entries[1]]);
    expect(found.total).toBe(1);
  });

  it("leaves the list whole with nothing typed", () => {
    expect(searched(list, "  ")).toBe(list);
  });
});
