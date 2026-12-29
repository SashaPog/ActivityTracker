import { describe, expect, it } from "vitest";
import type { Detail, DetailEntry } from "../api";
import { detailRows, foldShort, expandable, searchedDetail } from "./detail";

const MIN = 60_000;

function e(
  title: string | null,
  url: string | null,
  used: number,
): DetailEntry {
  return {
    title,
    url,
    active_ms: used,
    passive_ms: 0,
    afk_ms: 0,
    used_ms: used,
  };
}

function detail(entries: DetailEntry[]): Detail {
  return { range: { from_ms: 0, to_ms: 1 }, entries, total: entries.length };
}

describe("expandable", () => {
  it("opens sites, apps and no-site time, never alias or private", () => {
    expect(expandable({ type: "site", domain: "youtube.com" })).toBe(true);
    expect(expandable({ type: "no_site" })).toBe(true);
    expect(expandable({ type: "app", id: 1 })).toBe(true);
    expect(expandable({ type: "alias", id: 1 })).toBe(false);
    expect(expandable({ type: "private" })).toBe(false);
  });
});

describe("detailRows", () => {
  it("labels by title, then URL, else 'No title', with bars scaled", () => {
    const rows = detailRows(
      detail([
        e("Video 1", "youtube.com/watch?v=1", 40 * MIN),
        e(null, "youtube.com/feed", 10 * MIN),
        e(null, null, 0.1 * MIN),
      ]),
    );
    expect(rows.map((r) => [r.label, r.pct, r.untitled])).toEqual([
      ["Video 1", 100, false],
      ["youtube.com/feed", 25, false],
      ["No title", 2, true],
    ]);
    expect(rows[0]?.hint).toBe("Video 1\nyoutube.com/watch?v=1");
    expect(new Set(rows.map((r) => r.id)).size).toBe(3);
  });

  it("is empty without data", () => {
    expect(detailRows(null)).toEqual([]);
  });
});

describe("foldShort (task F.1.14)", () => {
  const row = (id: string, usedMs: number) => ({
    id,
    label: id,
    hint: id,
    untitled: false,
    usedMs,
    pct: 0,
  });
  const ids = (rows: { id: string }[]) => rows.map((r) => r.id);
  const none = () => false;

  it("folds the rows under 10 s", () => {
    const rows = [row("a", 32_000), row("b", 2000), row("c", 10_000)];
    rows.push(row("d", 1000));
    const { shown, folded } = foldShort(rows, none);
    expect(ids(shown)).toEqual(["a", "c"]);
    expect(ids(folded)).toEqual(["b", "d"]);
  });

  it("folds nothing when that would not shorten or would empty the list", () => {
    const one = [row("a", 32_000), row("b", 2000)];
    expect(foldShort(one, none).shown).toEqual(one);
    const all = [row("a", 3000), row("b", 2000)];
    expect(foldShort(all, none).shown).toEqual(all);
  });

  it("keeps the row in front", () => {
    const rows = [row("a", 32_000), row("b", 2000), row("c", 1000)];
    rows.push(row("d", 1000));
    const { shown } = foldShort(rows, (r) => r.id === "c");
    expect(ids(shown)).toEqual(["a", "c"]);
  });
});

describe("searchedDetail", () => {
  const list = detail([
    e("Video 1", "youtube.com/watch?v=1", 40 * MIN),
    e(null, "youtube.com/feed", 10 * MIN),
  ]);

  it("finds by title and by address", () => {
    expect(searchedDetail(list, "video").total).toBe(1);
    expect(searchedDetail(list, "watch?v").entries[0]?.title).toBe("Video 1");
    expect(searchedDetail(list, "feed").entries).toEqual([list.entries[1]]);
  });

  it("leaves the list whole with nothing typed", () => {
    expect(searchedDetail(list, "")).toBe(list);
  });
});
