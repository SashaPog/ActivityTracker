// @vitest-environment jsdom
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { changedKeys, defaultsOf } from "./changed";
import { isFound, Marked, SearchContext } from "./search";

afterEach(cleanup);

describe("isFound", () => {
  it("wants every word, in any order and case, from where a word begins", () => {
    expect(isFound("Show seconds in the popup", "POPUP sec")).toBe(true);
    expect(isFound("Show seconds in the popup", "popup opacity")).toBe(false);
    expect(isFound("Restart", "start")).toBe(false);
    expect(isFound("Anything", "  ")).toBe(true);
  });

  it("takes signs as they are", () => {
    expect(isFound("Hotkey (global)", "(glob")).toBe(true);
    expect(isFound("Hotkey", ".*")).toBe(false);
  });
});

it("Marked marks the words found", () => {
  const { container } = render(
    <SearchContext value="sec">
      <Marked text="Show seconds, 60 sec" />
    </SearchContext>,
  );
  const marks = [...container.querySelectorAll("mark")];
  expect(marks.map((m) => m.textContent)).toEqual(["sec", "sec"]);
  expect(container.textContent).toBe("Show seconds, 60 sec");
});

it("changedKeys compares lists by content and skips what has no name", () => {
  const usual = { a: [] as string[], b: 1, secret: 1 };
  const names = { a: "A", b: "B" };
  expect(changedKeys({ a: [], b: 1, secret: 2 }, usual, names)).toEqual([]);
  const keys = changedKeys({ a: ["x"], b: 2, secret: 2 }, usual, names);
  expect(defaultsOf(usual, keys)).toEqual({ a: [], b: 1 });
});
